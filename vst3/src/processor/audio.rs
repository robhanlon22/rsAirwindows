//! Borrow VST3 buses for one process call. Load all inputs into private
//! storage before any outputs are written, including for in-place processing.

use std::slice;

use vst3::Steinberg::Vst::{ProcessData, SymbolicSampleSizes, SymbolicSampleSizes_};

use crate::engine::{Buses, Engine, Precision};

pub(super) fn precision(size: i32) -> Option<Precision> {
    match size as SymbolicSampleSizes {
        SymbolicSampleSizes_::kSample32 => Some(Precision::Single),
        SymbolicSampleSizes_::kSample64 => Some(Precision::Double),
        _ => None,
    }
}

// Check each level of the bus layout before dereferencing it. The caller
// remains responsible for the lifetime and size of each non-null allocation.
fn aligned_non_null<T>(p: *mut T) -> bool {
    !p.is_null() && p.is_aligned()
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
    /// Return `Ok(None)` for parameter-only calls with no audio to render.
    ///
    /// # Safety
    /// Non-null pointers in `data` must follow the VST3 bus layout for its
    /// symbolic sample size and remain valid throughout `'call`. Each active
    /// input must have `frames` readable samples and each active output must have
    /// `frames` writable samples. Audio channels may overlap one another but
    /// must be disjoint from engine storage and the host's bus metadata.
    pub(super) unsafe fn read(
        data: &'call ProcessData,
        engine: &mut Engine,
        frames: usize,
    ) -> Result<Option<Self>, ()> {
        // Some hosts rely on kDefaultActive and never call activateBus.
        // When the host manages activation, only explicitly enabled buses run.
        let buses = engine.buses.unwrap_or(Buses::STEREO);
        if frames == 0 || (data.numInputs == 0 && data.numOutputs == 0) || !buses.output {
            return Ok(None);
        }
        if !(0..=1).contains(&data.numInputs)
            || (buses.input && (data.numInputs != 1 || !aligned_non_null(data.inputs)))
            || data.numOutputs != 1
            || !aligned_non_null(data.outputs)
        {
            return Err(());
        }
        // SAFETY: Only active bus addresses are read. For a parameter flush
        // with zero channels there may be no other initialized fields.
        let (input_count, output_count) = unsafe {
            (
                buses.input.then(|| (*data.inputs).numChannels),
                (*data.outputs).numChannels,
            )
        };
        if output_count == 0 && input_count.unwrap_or(0) == 0 {
            return Ok(None);
        }
        if output_count != 2
            || input_count.is_some_and(|count| count != 2)
            || precision(data.symbolicSampleSize) != Some(engine.precision)
        {
            return Err(());
        }
        // SAFETY: Active channel arrays are stereo. The sample size agrees
        // with setup and selects the correct union member for both buses.
        let outputs = unsafe {
            let input = buses.input.then(|| data.inputs.read());
            match engine.precision {
                Precision::Single => load(
                    engine,
                    frames,
                    input.map(|bus| (bus.silenceFlags, bus.__field0.channelBuffers32)),
                    (*data.outputs).__field0.channelBuffers32,
                    |dst, src| {
                        // Classify before widening. A subnormal float becomes
                        // a normal double and can trigger a full quantizer step.
                        for (slot, &sample) in dst.iter_mut().zip(src) {
                            *slot = if sample.is_normal() {
                                f64::from(sample)
                            } else {
                                0.
                            };
                        }
                    },
                )
                .map(Outputs::F32),
                Precision::Double => load(
                    engine,
                    frames,
                    input.map(|bus| (bus.silenceFlags, bus.__field0.channelBuffers64)),
                    (*data.outputs).__field0.channelBuffers64,
                    // Wet processing prepares doubles at DSP entry. The
                    // dry delay only copies them until the output check.
                    <[f64]>::copy_from_slice,
                )
                .map(Outputs::F64),
            }
        }
        .ok_or(())?;
        Ok(Some(Self {
            data,
            frames,
            outputs,
        }))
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
                    for (j, &sample) in samples.iter().enumerate() {
                        let value = if sample.is_normal() { sample } else { 0. };
                        // SAFETY: As above, raw stores allow uninitialized or
                        // overlapping host channels after all inputs are read.
                        unsafe { out[i].add(j).write(value) };
                    }
                }
            }
        }
    }
}

/// # Safety
/// Non-null input and output pointers must each address two initialized channel
/// pointers. Non-silent, non-null inputs must supply `frames` initialized samples
/// of type `T` disjoint from the engine storage.
unsafe fn load<T>(
    engine: &mut Engine,
    frames: usize,
    input: Option<(u64, *mut *mut T)>,
    outputs: *mut *mut T,
    copy: impl Fn(&mut [f64], &[T]),
) -> Option<[*mut T; 2]> {
    if !aligned_non_null(outputs) {
        return None;
    }
    // SAFETY: A stereo output holds two pointers of the selected sample type.
    let outputs = unsafe { outputs.cast::<[*mut T; 2]>().read() };
    if !outputs.into_iter().all(aligned_non_null) {
        return None;
    }
    let Some((silence, inputs)) = input else {
        // Tails and generators still render when the host disables the input.
        engine.left.get_mut(..frames)?.fill(0.0);
        engine.right.get_mut(..frames)?.fill(0.0);
        return Some(outputs);
    };
    if !aligned_non_null(inputs) {
        return None;
    }
    // SAFETY: The active input has the same stereo pointer array layout.
    let inputs = unsafe { inputs.cast::<[*mut T; 2]>().read() };
    for (i, channel) in [&mut engine.left, &mut engine.right]
        .into_iter()
        .enumerate()
    {
        let channel = channel.get_mut(..frames)?;
        if silence & (1 << i) != 0 {
            channel.fill(0.0);
            continue;
        }
        if !aligned_non_null(inputs[i]) {
            return None;
        }
        // SAFETY: This input is non-silent with a full block of samples.
        // Any aliasing output writes wait until both input borrows have ended.
        let src = unsafe { slice::from_raw_parts(inputs[i], frames) };
        copy(channel, src);
    }
    Some(outputs)
}
