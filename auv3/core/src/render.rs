//! Validate the complete render before advancing any audio or meter state.
use crate::Events;
use block2::{DynBlock, RcBlock};
use objc2_audio_toolbox::{
    self as au, AURenderPullInputBlock, AudioUnitRenderActionFlags as Flags,
};
use objc2_core_audio_types::{AudioBuffer, AudioBufferList, AudioTimeStamp};
use std::{ffi::c_void, ptr::NonNull};

/// AudioToolbox's AUInternalRenderBlock, with the event union left opaque.
pub type Internal = dyn Fn(
    NonNull<Flags>,
    NonNull<AudioTimeStamp>,
    u32,
    isize,
    NonNull<AudioBufferList>,
    *const c_void,
    AURenderPullInputBlock,
) -> i32;

type Pull =
    dyn Fn(NonNull<Flags>, NonNull<AudioTimeStamp>, u32, isize, NonNull<AudioBufferList>) -> i32;

#[repr(C)]
struct List {
    count: u32,
    buffers: [AudioBuffer; 2],
}
const _: () =
    assert!(std::mem::offset_of!(List, buffers) == std::mem::offset_of!(AudioBufferList, mBuffers));

/// Storage allocated during resource negotiation. The host can supply
/// crossed input and output pointers or reuse a previous output loan.
/// Only the loan planes ever cross the ABI boundary.
#[derive(Debug)]
pub struct Buffers {
    inputs: usize,
    outputs: usize,
    loans: [Vec<f32>; 2],
    work: [Vec<f32>; 2],
}

impl Buffers {
    /// Reject unsupported channel counts or a zero or excessive frame limit.
    #[must_use]
    pub fn new(max: u32, inputs: usize, outputs: usize) -> Option<Self> {
        if !(1..=1_048_576).contains(&max)
            || !(1..=2).contains(&inputs)
            || !(1..=2).contains(&outputs)
        {
            return None;
        }
        let planes = || std::array::from_fn(|_| vec![0.; max as usize]);
        Some(Self {
            inputs,
            outputs,
            loans: planes(),
            work: planes(),
        })
    }
}

/// A copied Objective-C render block. The host can retain this independently
/// of the unit and editor, so capture owned state in the render callback.
pub struct RenderBlock(RcBlock<Internal>);

impl std::fmt::Debug for RenderBlock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("RenderBlock").field(&self.as_ptr()).finish()
    }
}

impl RenderBlock {
    /// Create a single-bus block. The callback must be real-time safe and
    /// return a Core Audio error code on contention or unallocated resources.
    pub fn new(render: impl Fn(Request<'_>) -> Result<(), i32> + 'static) -> Self {
        Self(RcBlock::new(
            move |flags, time, frames, bus, io, events, pull: AURenderPullInputBlock| {
                if bus != 0 {
                    return au::kAudioUnitErr_InvalidElement;
                }
                // SAFETY: Only an AU host calls this private block. The optional
                // pull callback, timestamp and buffer descriptors live until return.
                let Some(pull) = (unsafe { pull.as_ref() }) else {
                    return au::kAudioUnitErr_NoConnection;
                };
                render(Request {
                    flags,
                    time,
                    frames,
                    io,
                    events,
                    pull,
                })
                .err()
                .unwrap_or(0)
            },
        ))
    }

    /// Return the unit-owned +0 pointer for its internalRenderBlock selector.
    /// Hosts must copy the block to use it after the unit is released.
    #[must_use]
    pub fn as_ptr(&self) -> *mut DynBlock<Internal> {
        RcBlock::as_ptr(&self.0)
    }
}

/// All native pointers are borrowed only for this render callback.
pub struct Request<'a> {
    flags: NonNull<Flags>,
    time: NonNull<AudioTimeStamp>,
    frames: u32,
    io: NonNull<AudioBufferList>,
    events: *const c_void,
    pull: &'a DynBlock<Pull>,
}

impl std::fmt::Debug for Request<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Request")
            .field("frames", &self.frames)
            .finish_non_exhaustive()
    }
}

impl Request<'_> {
    /// Pull input, render and write the selected channels. Keep buffers alive
    /// until the next render or deallocation. A mono input has a zero right
    /// plane. A mono output uses only the left plane. Pass-through requires
    /// no writes from the callback. Silent pulls still reach the callback.
    ///
    /// # Errors
    /// Propagates pull and processing errors. Invalid lists and excessive
    /// frame counts fail before the processor sees the request.
    pub fn process(
        mut self,
        buffers: &mut Buffers,
        run: impl FnOnce([&mut [f32]; 2], Events<'_>) -> Result<(), i32>,
    ) -> Result<(), i32> {
        let n = self.frames as usize;
        if n > buffers.work[0].len() {
            return Err(au::kAudioUnitErr_TooManyFramesToProcess);
        }
        // SAFETY: The host lends the list with its initialized descriptor count.
        if unsafe { (*self.io.as_ptr()).mNumberBuffers } as usize != buffers.outputs {
            return Err(au::kAudioUnitErr_FormatNotSupported);
        }
        let bytes = self.frames * size_of::<f32>() as u32;
        let mut loans = buffers.loans.each_mut().map(|v| v.as_mut_ptr().cast());
        let mut input = List {
            count: buffers.inputs as u32,
            buffers: loans.map(|data| AudioBuffer {
                mNumberChannels: 1,
                mDataByteSize: bytes,
                mData: data,
            }),
        };
        // SAFETY: This invocation exclusively owns the render flags.
        unsafe {
            self.flags
                .as_mut()
                .remove(Flags::UnitRenderAction_OutputIsSilence);
        };
        let code = self.pull.call((
            self.flags,
            self.time,
            self.frames,
            0,
            NonNull::from(&mut input).cast(),
        ));
        if code != 0 {
            return Err(code);
        }
        // SAFETY: Check counts again after the callback, before accessing any
        // variable-length output descriptor.
        let outputs = unsafe { (*self.io.as_ptr()).mNumberBuffers } as usize;
        if input.count as usize != buffers.inputs || outputs != buffers.outputs {
            return Err(au::kAudioUnitErr_FormatNotSupported);
        }
        // SAFETY: The output list contains the validated number of writable
        // descriptors. Input and output audio can overlap, descriptors cannot.
        let output = unsafe {
            std::slice::from_raw_parts_mut(
                (&raw mut (*self.io.as_ptr()).mBuffers).cast::<AudioBuffer>(),
                buffers.outputs,
            )
        };
        if output
            .iter()
            .any(|b| b.mNumberChannels != 1 || (!b.mData.is_null() && b.mDataByteSize < bytes))
        {
            return Err(au::kAudioUnitErr_FormatNotSupported);
        }
        // SAFETY: The host returns initialized flags even for a silent pull.
        let silent = unsafe {
            self.flags
                .as_ref()
                .contains(Flags::UnitRenderAction_OutputIsSilence)
        };
        for (i, dst) in buffers.work.iter_mut().enumerate() {
            if silent || i >= buffers.inputs || n == 0 {
                dst[..n].fill(0.);
                continue;
            }
            let src = &input.buffers[i];
            if src.mData.is_null() || src.mDataByteSize < bytes || src.mNumberChannels != 1 {
                return Err(au::kAudioUnitErr_FormatNotSupported);
            }
            // SAFETY: Checked host source spans n samples. Private work planes
            // never alias it. A byte copy preserves NaN payloads and signed zero.
            unsafe {
                std::ptr::copy_nonoverlapping(
                    src.mData.cast::<u8>(),
                    dst.as_mut_ptr().cast(),
                    bytes as usize,
                );
            }
        }
        // SAFETY: Events and timestamp are live for the current callback.
        let events = unsafe { Events::borrowed(self.events, self.time.as_ref().mSampleTime, n) };
        run(buffers.work.each_mut().map(|v| &mut v[..n]), events)?;

        if buffers.outputs == 2 && (output[0].mData == loans[1] || output[1].mData == loans[0]) {
            loans.swap(0, 1);
        }
        let mut quiet = true;
        for ((dst, src), loan) in output.iter_mut().zip(&buffers.work).zip(loans) {
            if dst.mData.is_null() {
                dst.mData = loan;
            }
            dst.mDataByteSize = bytes;
            quiet &= src[..n].iter().all(|&sample| sample == 0.);
            // SAFETY: The checked destination or scratch loan spans n samples.
            // Work storage is never passed to the host so cannot alias it.
            unsafe {
                std::ptr::copy_nonoverlapping(
                    src.as_ptr().cast::<u8>(),
                    dst.mData.cast(),
                    bytes as usize,
                );
            }
        }
        // SAFETY: Recompute after rendering so generators and reverb tails
        // continue to sound even when the input is marked silent.
        unsafe {
            self.flags
                .as_mut()
                .set(Flags::UnitRenderAction_OutputIsSilence, quiet);
        };
        Ok(())
    }
}

#[cfg(test)]
mod tests;
