//! Borrow VST3 buses for one process call. Load all inputs into private
//! storage before any outputs are written, including for in-place processing.

use std::{ptr, slice};

use vst3::Steinberg::Vst::{ProcessData, SymbolicSampleSizes, SymbolicSampleSizes_};

use crate::engine::{Engine, Precision};

pub(super) fn precision(size: i32) -> Option<Precision> {
    match size as SymbolicSampleSizes {
        SymbolicSampleSizes_::kSample32 => Some(Precision::Single),
        SymbolicSampleSizes_::kSample64 => Some(Precision::Double),
        _ => None,
    }
}

enum Outputs {
    F32([*mut f32; 2]),
    F64([*mut f64; 2]),
}

/// The private fields tie output type, extent and lifetime to the same read.
pub(super) struct Audio<'call> {
    data: &'call ProcessData,
    frames: usize,
    outputs: Outputs,
}

impl<'call> Audio<'call> {
    /// Copy both channels into the engine and retain the output addresses.
    ///
    /// # Safety
    /// Non-null pointers in `data` must follow the VST3 bus layout for its
    /// symbolic sample size and remain valid throughout `'call`. Each active
    /// input must have `frames` readable samples and each output must have
    /// `frames` writable samples. Audio channels may overlap one another but
    /// must be disjoint from engine storage and the host's bus metadata.
    pub(super) unsafe fn read(
        data: &'call ProcessData,
        engine: &mut Engine,
        frames: usize,
    ) -> Option<Self> {
        if data.numInputs != 1
            || data.numOutputs != 1
            || data.inputs.is_null()
            || data.outputs.is_null()
        {
            return None;
        }
        // SAFETY: Both bus pointers address one live bus. Only read initialized
        // fields of the output, whose silence flags may still be uninitialized.
        let (input, output_count) = unsafe { (data.inputs.read(), (*data.outputs).numChannels) };
        if input.numChannels != 2 || output_count != 2 {
            return None;
        }
        // SAFETY: Both channel arrays are stereo. The symbolic sample size
        // identifies the active union member for both buses.
        let outputs = unsafe {
            match precision(data.symbolicSampleSize)? {
                Precision::Single => Outputs::F32(load(
                    engine,
                    frames,
                    input.silenceFlags,
                    input.__field0.channelBuffers32,
                    (*data.outputs).__field0.channelBuffers32,
                )?),
                Precision::Double => Outputs::F64(load(
                    engine,
                    frames,
                    input.silenceFlags,
                    input.__field0.channelBuffers64,
                    (*data.outputs).__field0.channelBuffers64,
                )?),
            }
        };
        Some(Self {
            data,
            frames,
            outputs,
        })
    }

    pub(super) fn precision(&self) -> Precision {
        match self.outputs {
            Outputs::F32(_) => Precision::Single,
            Outputs::F64(_) => Precision::Double,
        }
    }

    pub(super) fn write(self, engine: &Engine) {
        // SAFETY: The checked output bus is writable until this call ends.
        unsafe { (*self.data.outputs).silenceFlags = 0 };
        for (i, channel) in [&engine.left, &engine.right].into_iter().enumerate() {
            let samples = &channel[..self.frames];
            match self.outputs {
                Outputs::F32(out) => {
                    for (j, sample) in samples.iter().enumerate() {
                        let value = *sample as f32;
                        let value = if value.is_normal() { value } else { 0.0 };
                        // SAFETY: The output holds exactly this many writable
                        // samples. Raw stores allow uninitialized host buffers.
                        unsafe { out[i].add(j).write(value) };
                    }
                }
                Outputs::F64(out) => {
                    // SAFETY: The checked output spans the block and cannot
                    // alias the private scratch slice.
                    unsafe { ptr::copy_nonoverlapping(samples.as_ptr(), out[i], samples.len()) };
                }
            }
        }
    }
}

/// # Safety
/// Non-null input and output pointers must each address two initialized channel
/// pointers. Non-silent, non-null inputs must supply `frames` initialized samples
/// of type `T` disjoint from the engine storage.
unsafe fn load<T: Copy + Into<f64>>(
    engine: &mut Engine,
    frames: usize,
    silence: u64,
    inputs: *mut *mut T,
    outputs: *mut *mut T,
) -> Option<[*mut T; 2]> {
    // SAFETY: A stereo bus holds two pointers of the selected sample type.
    let inputs = unsafe { *inputs.cast::<[*mut T; 2]>().as_ref()? };
    // SAFETY: The output has the same array layout. Copy only the addresses.
    let outputs = unsafe { *outputs.cast::<[*mut T; 2]>().as_ref()? };
    if outputs.iter().any(|p| p.is_null()) {
        return None;
    }
    for (i, channel) in [&mut engine.left, &mut engine.right]
        .into_iter()
        .enumerate()
    {
        let channel = channel.get_mut(..frames)?;
        if silence & (1 << i) != 0 {
            channel.fill(0.0);
            continue;
        }
        if inputs[i].is_null() {
            return None;
        }
        // SAFETY: This input is non-silent with a full block of samples.
        // Any aliasing output writes wait until both input borrows have ended.
        let src = unsafe { slice::from_raw_parts(inputs[i], frames) };
        for (dst, sample) in channel.iter_mut().zip(src) {
            let value = (*sample).into();
            *dst = if value.is_normal() { value } else { 0.0 };
        }
    }
    Some(outputs)
}
