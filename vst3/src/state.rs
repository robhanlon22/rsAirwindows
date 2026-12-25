//! Atomically published parameter values and versioned VST3 state chunks.

mod presets;

pub(crate) use presets::{ActivePreset, Presets};
use std::sync::atomic::{AtomicU64, Ordering};

use airwindows_dsp::{Metadata, presets::Revision};
use vst3::ComRef;
use vst3::Steinberg::{
    IBStream, IBStreamTrait, TUID, kInvalidArgument, kResultFalse, kResultOk, tresult,
};

use crate::Role;

// The byte layout is part of the session format. All numbers are little-endian.
const MAGIC: &[u8; 4] = b"rsV1";
const COUNT_OFFSET: usize = MAGIC.len() + size_of::<TUID>();
const HEADER_LEN: usize = COUNT_OFFSET + size_of::<u32>();

// Keep the previous queue endpoint at host precision for the implicit point
// at -1. Valid values are nonnegative, so the sign bit can tag pending setup
// messages without racing the queue. Session files still store kernel f32s.
const AWAITING_ECHO: u64 = 1 << 63;

// VST3 divides [0,1] into equal-width bins. The kernel's selector (including
// old presets) can use different thresholds and even narrow, uneven bins.
pub(crate) fn choice(steps: usize, value: f64) -> usize {
    ((value * (steps + 1) as f64) as usize).min(steps)
}

pub(crate) fn from_kernel(desc: &Metadata, index: usize, value: f64) -> f64 {
    desc.menu_index(index, value)
        .map_or(value, |i| i as f64 / desc.menu_steps(index) as f64)
}

pub(crate) fn to_kernel(desc: &Metadata, index: usize, value: f64) -> f64 {
    let steps = desc.menu_steps(index);
    if steps == 0 {
        value
    } else {
        desc.menu_value(index, choice(steps, value))
            .unwrap_or_default()
    }
}

/// One normalized value per parameter followed by bypass. The host may
/// request a snapshot concurrently with processing, so neither path borrows
/// the other's memory. The audio thread never waits for a state operation.
pub(crate) struct State {
    pub(crate) desc: &'static Metadata,
    values: Box<[AtomicU64]>,
    pub(crate) revision: Revision,
}

impl State {
    pub(crate) fn new(desc: &'static Metadata) -> Self {
        let values = desc
            .params
            .iter()
            .enumerate()
            .map(|(i, p)| AtomicU64::new(from_kernel(desc, i, f64::from(p.default)).to_bits()))
            .chain(std::iter::once(AtomicU64::new(0)))
            .collect();
        Self {
            desc,
            values,
            revision: Revision::default(),
        }
    }

    pub(crate) fn latency(&self, rate: f64) -> u32 {
        self.desc.configured_latency(rate, |i| self.get(i as u32))
    }

    pub(crate) fn len(&self) -> usize {
        self.values.len()
    }

    pub(crate) fn bypass_id(&self) -> u32 {
        self.desc.params.len() as u32
    }

    pub(crate) fn normalized(&self, id: u32) -> f64 {
        self.values.get(id as usize).map_or(0., |v| {
            f64::from_bits(v.load(Ordering::Relaxed) & !AWAITING_ECHO)
        })
    }

    pub(crate) fn get(&self, id: u32) -> f32 {
        to_kernel(self.desc, id as usize, self.normalized(id)) as f32
    }

    fn canonical(&self, id: u32, value: f64) -> f64 {
        let steps = if id == self.bypass_id() {
            1
        } else {
            self.desc.menu_steps(id as usize)
        };
        if steps == 0 {
            value.clamp(0., 1.).abs()
        } else {
            choice(steps, value) as f64 / steps as f64
        }
    }

    pub(crate) fn set(&self, id: u32, value: f64) -> tresult {
        let Some(slot) = self.values.get(id as usize) else {
            return kInvalidArgument;
        };
        if !value.is_finite() {
            return kInvalidArgument;
        }
        slot.store(self.canonical(id, value).to_bits(), Ordering::Relaxed);
        kResultOk
    }

    pub(crate) fn receive_setup(&self, value: f64) -> tresult {
        let Some(index) = self.desc.setup_parameter() else {
            return kResultFalse;
        };
        if !(0.0..=1.0).contains(&value) {
            return kInvalidArgument;
        }
        let bits = from_kernel(self.desc, index, value).to_bits();
        self.values[index].store(AWAITING_ECHO | bits, Ordering::Relaxed);
        kResultOk
    }

    pub(crate) fn disconnect(&self) {
        if let Some(index) = self.desc.setup_parameter() {
            self.values[index].fetch_and(!AWAITING_ECHO, Ordering::Relaxed);
        }
    }

    /// Queue-only hosts can change setup directly. After a controller
    /// message, wait for the same menu choice to reach the audio queue.
    /// A concurrent controller edit or preset always wins the exchange.
    pub(crate) fn queue_setup(&self, index: usize, value: f64) {
        let slot = &self.values[index];
        let current = slot.load(Ordering::Relaxed);
        let incoming = self.canonical(index as u32, value).to_bits();
        if current & AWAITING_ECHO != 0 && current & !AWAITING_ECHO != incoming {
            return;
        }
        let _ = slot.compare_exchange(current, incoming, Ordering::Relaxed, Ordering::Relaxed);
    }

    fn chunk_len(&self) -> usize {
        HEADER_LEN + self.len() * size_of::<f32>()
    }

    fn header(&self) -> [u8; HEADER_LEN] {
        let mut bytes = [0; HEADER_LEN];
        let class = Role::Processor.bytes(self.desc.key);
        bytes[..MAGIC.len()].copy_from_slice(MAGIC);
        bytes[MAGIC.len()..COUNT_OFFSET].copy_from_slice(&class);
        bytes[COUNT_OFFSET..].copy_from_slice(&(self.len() as u32).to_le_bytes());
        bytes
    }

    fn encode(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.chunk_len());
        bytes.extend_from_slice(&self.header());
        self.revision.read(|| {
            bytes.truncate(HEADER_LEN);
            for i in 0..self.len() {
                bytes.extend_from_slice(&self.get(i as u32).to_le_bytes());
            }
        });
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
        self.revision.publish(|| {
            for (id, value) in values.enumerate() {
                self.set(id as u32, from_kernel(self.desc, id, f64::from(value)));
            }
        });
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
    use airwindows_catalog::CATALOG;

    #[test]
    fn old_chunks_preserve_the_selected_label_even_between_host_bins() {
        for desc in CATALOG {
            let state = State::new(desc);
            for id in 0..desc.params.len() {
                let Some(menu) = desc.menu(id) else {
                    continue;
                };
                for j in 0..=menu.labels.len() {
                    let raw = j as f32 / menu.labels.len() as f32;
                    let mut chunk = state.encode();
                    let offset = HEADER_LEN + id * 4;
                    chunk[offset..offset + 4].copy_from_slice(&raw.to_le_bytes());
                    assert_eq!(state.restore(&chunk), kResultOk);
                    assert_eq!(menu.index(state.get(id as u32)), menu.index(raw));
                    assert_eq!(
                        state.normalized(id as u32),
                        menu.index(raw) as f64 / (menu.labels.len() - 1) as f64
                    );
                }
            }
        }
    }

    #[test]
    fn madoggy_restores_circuit_and_compensation_together() {
        let desc = airwindows_catalog::CATALOG
            .iter()
            .find(|d| d.name == "Madoggy")
            .unwrap();
        let state = State::new(desc);
        let defaults = state.encode();
        assert_eq!(state.receive_setup(2.0 / 3.0), kResultOk);
        assert_eq!(state.encode(), defaults);
        assert_eq!(state.restore(&defaults), kResultOk);
        state.queue_setup(2, 1.0);
        assert_eq!(state.latency(48_000.0), 84);
        assert_eq!(state.get(3), 1.0);
        state.set(2, 1.0 / 3.0);
        state.set(3, 0.0);
        let original = state.encode();
        assert_eq!(state.restore(&defaults), kResultOk);
        assert_eq!(state.get(3), 1.0);
        assert_eq!(state.latency(96_000.0), 80);
        assert_eq!(state.restore(&original), kResultOk);
        assert_eq!(state.get(3), 0.0);
        assert_eq!(state.latency(96_000.0), 64);
    }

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
