//! Atomically published parameter values and versioned VST3 state chunks.

use std::sync::atomic::{AtomicU32, Ordering};

use airwindows_dsp::Descriptor;
use vst3::ComRef;
use vst3::Steinberg::{
    IBStream, IBStreamTrait, TUID, kInvalidArgument, kResultFalse, kResultOk, tresult,
};

use crate::Role;

// The byte layout is part of the session format. All numbers are little-endian.
const MAGIC: &[u8; 4] = b"rsV1";
const COUNT_OFFSET: usize = MAGIC.len() + size_of::<TUID>();
const HEADER_LEN: usize = COUNT_OFFSET + size_of::<u32>();

/// One normalized value per parameter followed by bypass. The host may
/// request a snapshot concurrently with processing, so neither path borrows
/// the other's memory. The audio thread never waits for a state operation.
pub(crate) struct State {
    pub(crate) desc: &'static Descriptor,
    values: Box<[AtomicU32]>,
}

impl State {
    pub(crate) fn new(desc: &'static Descriptor) -> Self {
        let values = desc
            .params
            .iter()
            .map(|p| AtomicU32::new(p.default.to_bits()))
            .chain(std::iter::once(AtomicU32::new(0)))
            .collect();
        Self { desc, values }
    }

    pub(crate) fn len(&self) -> usize {
        self.values.len()
    }

    pub(crate) fn bypass_id(&self) -> u32 {
        self.desc.params.len() as u32
    }

    pub(crate) fn get(&self, id: u32) -> f32 {
        self.values
            .get(id as usize)
            .map_or(0.0, |v| f32::from_bits(v.load(Ordering::Relaxed)))
    }

    pub(crate) fn set(&self, id: u32, value: f64) -> tresult {
        let Some(slot) = self.values.get(id as usize) else {
            return kInvalidArgument;
        };
        if !value.is_finite() {
            return kInvalidArgument;
        }
        let normalized = if id == self.bypass_id() {
            f32::from(value >= 0.5)
        } else {
            value.clamp(0.0, 1.0) as f32
        };
        slot.store(normalized.to_bits(), Ordering::Relaxed);
        kResultOk
    }

    fn chunk_len(&self) -> usize {
        HEADER_LEN + self.len() * size_of::<f32>()
    }

    fn header(&self) -> [u8; HEADER_LEN] {
        let mut bytes = [0; HEADER_LEN];
        let class = Role::Processor.id(self.desc).map(|b| b as u8);
        bytes[..MAGIC.len()].copy_from_slice(MAGIC);
        bytes[MAGIC.len()..COUNT_OFFSET].copy_from_slice(&class);
        bytes[COUNT_OFFSET..].copy_from_slice(&(self.len() as u32).to_le_bytes());
        bytes
    }

    fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.chunk_len());
        bytes.extend_from_slice(&self.header());
        for value in &self.values {
            bytes.extend_from_slice(&value.load(Ordering::Relaxed).to_le_bytes());
        }
        bytes
    }

    fn restore(&self, bytes: &[u8]) -> tresult {
        let header = self.header();
        let Some(payload) = bytes.strip_prefix(header.as_slice()) else {
            return kResultFalse;
        };
        let (words, trailing) = payload.as_chunks::<{ size_of::<f32>() }>();
        if words.len() != self.len() || !trailing.is_empty() {
            return kResultFalse;
        }
        let values = words.iter().copied().map(f32::from_le_bytes);
        // Validate all fields before publishing any of them.
        if values.clone().any(|v| !(0.0..=1.0).contains(&v)) {
            return kResultFalse;
        }
        for (id, value) in values.enumerate() {
            self.set(id as u32, f64::from(value));
        }
        kResultOk
    }

    /// Read and validate a complete chunk before changing any control.
    ///
    /// # Safety
    /// A non-null stream must implement the VST3 `IBStream` read contract and
    /// remain live until this callback returns.
    pub(crate) unsafe fn load(&self, stream: *mut IBStream) -> tresult {
        // SAFETY: The VST3 caller owns this interface throughout the callback.
        let Some(stream) = (unsafe { ComRef::from_raw(stream) }) else {
            return kInvalidArgument;
        };
        let mut bytes = vec![0u8; self.chunk_len()];
        if transfer(&mut bytes, |remaining, read| {
            // SAFETY: The slice has exactly the requested writable extent.
            unsafe { stream.read(remaining.as_mut_ptr().cast(), remaining.len() as i32, read) }
        }) != kResultOk
        {
            return kResultFalse;
        }
        self.restore(&bytes)
    }

    /// Write one snapshot without retaining any host storage.
    ///
    /// # Safety
    /// A non-null stream must implement the VST3 `IBStream` write contract and
    /// remain live until this callback returns.
    pub(crate) unsafe fn save(&self, stream: *mut IBStream) -> tresult {
        // SAFETY: The VST3 caller owns this interface throughout the callback.
        let Some(stream) = (unsafe { ComRef::from_raw(stream) }) else {
            return kInvalidArgument;
        };
        let mut bytes = self.encode();
        transfer(&mut bytes, |remaining, written| {
            // SAFETY: The initialized slice lives through the write.
            unsafe {
                stream.write(
                    remaining.as_mut_ptr().cast(),
                    remaining.len() as i32,
                    written,
                )
            }
        })
    }
}

// A successful IBStream call can transfer only part of the chunk. Require
// forward progress and never accept a count beyond the supplied buffer.
fn transfer(
    mut bytes: &mut [u8],
    mut operation: impl FnMut(&mut [u8], &mut i32) -> tresult,
) -> tresult {
    while !bytes.is_empty() {
        let mut count = 0;
        if operation(bytes, &mut count) != kResultOk || count <= 0 {
            return kResultFalse;
        }
        let Some(remaining) = bytes.get_mut(count as usize..) else {
            return kResultFalse;
        };
        bytes = remaining;
    }
    kResultOk
}

#[cfg(test)]
mod tests {
    use super::*;
    use airwindows_dsp::CATALOG;

    #[test]
    fn partial_stream_transfers_resume_at_the_next_byte() {
        let state = State::new(&CATALOG[0]);
        let mut source = state.encode();
        let mut written = Vec::new();
        assert_eq!(
            transfer(&mut source, |bytes, count| {
                let n = bytes.len().min(3);
                written.extend_from_slice(&bytes[..n]);
                *count = n as i32;
                kResultOk
            }),
            kResultOk
        );
        assert_eq!(written, source);
        let mut input = written.as_slice();
        let mut destination = vec![0; source.len()];
        assert_eq!(
            transfer(&mut destination, |bytes, count| {
                let n = bytes.len().min(5);
                bytes[..n].copy_from_slice(&input[..n]);
                input = &input[n..];
                *count = n as i32;
                kResultOk
            }),
            kResultOk
        );
        assert_eq!(destination, source);
        for invalid in [-1, 0, source.len() as i32 + 1] {
            assert_eq!(
                transfer(&mut source, |_, count| {
                    *count = invalid;
                    kResultOk
                }),
                kResultFalse
            );
        }
    }

    #[test]
    fn invalid_chunks_do_not_overwrite_existing_values() {
        for desc in CATALOG {
            let state = State::new(desc);
            let good = state.encode();
            state.set(0, 1.0);
            let changed = state.encode();
            assert_ne!(state.restore(&good[1..]), kResultOk);
            assert_ne!(state.restore(&good[..good.len() - 1]), kResultOk);
            let mut other = good.clone();
            other[MAGIC.len()] ^= 1;
            assert_ne!(state.restore(&other), kResultOk, "wrong effect identifier");
            let mut bad = good.clone();
            let last = bad.len() - 4;
            bad[last..].copy_from_slice(&f32::NAN.to_le_bytes());
            assert_ne!(state.restore(&bad), kResultOk);
            assert_eq!(state.encode(), changed);
            assert_eq!(state.restore(&good), kResultOk);
            assert_eq!(state.encode(), good);
        }
    }
}
