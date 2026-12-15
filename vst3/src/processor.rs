//! VST3 processor lifecycle and sample-offset automation.
mod audio;

use audio::{Audio, precision};
use std::sync::atomic::{AtomicU64, Ordering};

use airwindows_dsp::Descriptor;
use atomic_refcell::AtomicRefCell;
use vst3::Steinberg::Vst::{
    BusDirection, BusDirections, BusDirections_, BusInfo, BusInfo_, BusType, BusTypes_,
    IAudioProcessor, IAudioProcessorTrait, IComponent, IComponentTrait, IConnectionPoint,
    IConnectionPointTrait, IMessage, IParamValueQueueTrait, IParameterChanges,
    IParameterChangesTrait, IProcessContextRequirements, IProcessContextRequirementsTrait, IoMode,
    MediaType, MediaTypes_, ProcessData, ProcessSetup, RoutingInfo, SpeakerArr, SpeakerArrangement,
    kInfiniteTail,
};
use vst3::Steinberg::{
    FUnknown, IBStream, IPluginBaseTrait, TBool, TUID, kInvalidArgument, kNotImplemented,
    kResultFalse, kResultOk, kResultTrue, tresult,
};
use vst3::{Class, ComRef};

use crate::{Role, engine::Engine, state::State, wide};

// Limit memory reserved from the host-provided maximum block length.
const MAX_BLOCK_FRAMES: i32 = 1_048_576;

pub(crate) struct Processor {
    state: State,
    sample_rate: AtomicU64,
    engine: AtomicRefCell<Engine>,
}

impl Processor {
    pub(crate) fn new(desc: &'static Descriptor) -> Self {
        Self {
            state: State::new(desc),
            sample_rate: AtomicU64::new(44_100.0_f64.to_bits()),
            engine: AtomicRefCell::new(Engine::new(desc)),
        }
    }
}

impl Class for Processor {
    type Interfaces = (
        IComponent,
        IAudioProcessor,
        IProcessContextRequirements,
        IConnectionPoint,
    );
}

// Communication is one-way. Retaining the controller here would form a cycle.
impl IConnectionPointTrait for Processor {
    unsafe fn connect(&self, _: *mut IConnectionPoint) -> tresult {
        kResultOk
    }
    unsafe fn disconnect(&self, _: *mut IConnectionPoint) -> tresult {
        self.state.disconnect();
        kResultOk
    }
    unsafe fn notify(&self, message: *mut IMessage) -> tresult {
        // SAFETY: The peer owns the message throughout this callback.
        let Some(message) = (unsafe { ComRef::from_raw(message) }) else {
            return kInvalidArgument;
        };
        crate::setup::receive(&self.state, message)
    }
}

impl IPluginBaseTrait for Processor {
    unsafe fn initialize(&self, _: *mut FUnknown) -> tresult {
        kResultOk
    }
    unsafe fn terminate(&self) -> tresult {
        kResultOk
    }
}

fn valid_bus(media: MediaType, dir: BusDirection, index: i32) -> bool {
    media == MediaTypes_::kAudio as i32
        && index == 0
        && matches!(
            dir as BusDirections,
            BusDirections_::kInput | BusDirections_::kOutput
        )
}

impl IComponentTrait for Processor {
    unsafe fn getControllerClassId(&self, out: *mut TUID) -> tresult {
        if out.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: The host provides storage for a VST3 ID.
        unsafe { out.write(Role::Controller.id(self.state.desc)) };
        kResultOk
    }

    unsafe fn setIoMode(&self, _: IoMode) -> tresult {
        kResultOk
    }

    unsafe fn getBusCount(&self, media: MediaType, dir: BusDirection) -> i32 {
        i32::from(valid_bus(media, dir, 0))
    }

    unsafe fn getBusInfo(
        &self,
        media: MediaType,
        dir: BusDirection,
        index: i32,
        out: *mut BusInfo,
    ) -> tresult {
        if !valid_bus(media, dir, index) || out.is_null() {
            return kInvalidArgument;
        }
        let bus = BusInfo {
            mediaType: media,
            direction: dir,
            channelCount: 2,
            name: wide(if dir == BusDirections_::kInput as i32 {
                "Input"
            } else {
                "Output"
            }),
            busType: BusTypes_::kMain as BusType,
            flags: BusInfo_::BusFlags_::kDefaultActive,
        };
        // SAFETY: The host provides storage for one BusInfo.
        unsafe { out.write(bus) };
        kResultOk
    }

    unsafe fn getRoutingInfo(&self, _: *mut RoutingInfo, _: *mut RoutingInfo) -> tresult {
        kNotImplemented
    }

    unsafe fn activateBus(
        &self,
        media: MediaType,
        dir: BusDirection,
        index: i32,
        _: TBool,
    ) -> tresult {
        if valid_bus(media, dir, index) {
            kResultOk
        } else {
            kInvalidArgument
        }
    }

    unsafe fn setActive(&self, active: TBool) -> tresult {
        let Ok(mut engine) = self.engine.try_borrow_mut() else {
            return kResultFalse;
        };
        if active == 0 {
            engine.deactivate();
        } else if !engine.activate(self.state.desc) {
            return kResultFalse;
        }
        kResultOk
    }

    unsafe fn setState(&self, stream: *mut IBStream) -> tresult {
        // SAFETY: Forward the borrowed host stream only for this callback.
        unsafe { self.state.load(stream) }
    }

    unsafe fn getState(&self, stream: *mut IBStream) -> tresult {
        // SAFETY: Forward the borrowed host stream only for this callback.
        unsafe { self.state.save(stream) }
    }
}

impl IAudioProcessorTrait for Processor {
    unsafe fn setBusArrangements(
        &self,
        inputs: *mut SpeakerArrangement,
        n_in: i32,
        outputs: *mut SpeakerArrangement,
        n_out: i32,
    ) -> tresult {
        if n_in != 1 || n_out != 1 || inputs.is_null() || outputs.is_null() {
            return kResultFalse;
        }
        // SAFETY: Each input array has exactly one initialized element.
        if unsafe { *inputs == SpeakerArr::kStereo && *outputs == SpeakerArr::kStereo } {
            kResultTrue
        } else {
            kResultFalse
        }
    }

    unsafe fn getBusArrangement(
        &self,
        dir: BusDirection,
        index: i32,
        out: *mut SpeakerArrangement,
    ) -> tresult {
        if !valid_bus(MediaTypes_::kAudio as i32, dir, index) || out.is_null() {
            return kInvalidArgument;
        }
        // SAFETY: The host provides storage for one arrangement.
        unsafe { out.write(SpeakerArr::kStereo) };
        kResultOk
    }

    unsafe fn canProcessSampleSize(&self, size: i32) -> tresult {
        if precision(size).is_some() {
            kResultTrue
        } else {
            kResultFalse
        }
    }

    unsafe fn getLatencySamples(&self) -> u32 {
        let rate = f64::from_bits(self.sample_rate.load(Ordering::Relaxed));
        self.state.latency(rate)
    }

    unsafe fn setupProcessing(&self, setup: *mut ProcessSetup) -> tresult {
        // SAFETY: The host supplies initialized setup data during this call.
        let Some(setup) = (unsafe { setup.as_ref() }) else {
            return kInvalidArgument;
        };
        if !(44_100.0..=192_000.0).contains(&setup.sampleRate)
            || !(1..=MAX_BLOCK_FRAMES).contains(&setup.maxSamplesPerBlock)
            || precision(setup.symbolicSampleSize).is_none()
        {
            return kResultFalse;
        }
        let Ok(mut engine) = self.engine.try_borrow_mut() else {
            return kResultFalse;
        };
        let latency = self.state.desc.max_latency_at(setup.sampleRate);
        engine.setup(setup.sampleRate, setup.maxSamplesPerBlock as usize, latency);
        self.sample_rate
            .store(setup.sampleRate.to_bits(), Ordering::Relaxed);
        kResultOk
    }

    unsafe fn setProcessing(&self, active: TBool) -> tresult {
        if active == 0 {
            let Ok(mut engine) = self.engine.try_borrow_mut() else {
                return kResultFalse;
            };
            if !engine.stop() {
                return kResultFalse;
            }
        }
        kResultOk
    }

    unsafe fn process(&self, data: *mut ProcessData) -> tresult {
        // SAFETY: The host owns a live ProcessData for the call. All pointers
        // in it are consumed below, never saved in an instance.
        let Some(data) = (unsafe { data.as_ref() }) else {
            return kInvalidArgument;
        };
        let Ok(mut engine) = self.engine.try_borrow_mut() else {
            return kResultFalse;
        };
        let Ok(n) = usize::try_from(data.numSamples) else {
            return kInvalidArgument;
        };
        if n > engine.left.len() {
            return kInvalidArgument;
        }
        // Zero-frame flushes can have no audio buses. Still consume automation.
        let flush = n == 0 || (data.numInputs == 0 && data.numOutputs == 0);
        let audio = if flush {
            None
        } else {
            // SAFETY: VST3 supplies live bus and channel arrays for this
            // call. The audio buffers may alias, but cannot alias our engine.
            let Some(audio) = (unsafe { Audio::read(data, &mut engine, n) }) else {
                return kInvalidArgument;
            };
            Some(audio)
        };
        // SAFETY: The optional queue and its points belong to this process call.
        let changes = unsafe { ComRef::from_raw(data.inputParameterChanges) };
        engine.cursors.fill(0);
        let mut at = 0;
        loop {
            let end = advance(&self.state, changes, &mut engine.cursors, at, n);
            if let Some(audio) = &audio
                && !engine.render(&self.state, at..end, audio.precision())
            {
                return kResultFalse;
            }
            if end >= n {
                break;
            }
            at = end;
        }
        if let Some(audio) = audio {
            audio.write(&engine);
        }
        kResultOk
    }

    // No per-effect finite tail guarantee, e.g. generators and feedback FX.
    unsafe fn getTailSamples(&self) -> u32 {
        kInfiniteTail
    }
}

impl IProcessContextRequirementsTrait for Processor {
    unsafe fn getProcessContextRequirements(&self) -> u32 {
        0
    }
}

/// Apply all points at this sample and find the next boundary. Each queue
/// cursor advances monotonically, including duplicate sample offsets.
fn advance(
    state: &State,
    changes: Option<ComRef<'_, IParameterChanges>>,
    cursors: &mut [i32],
    at: usize,
    n: usize,
) -> usize {
    let Some(changes) = changes else { return n };
    let mut next = n;
    // SAFETY: ComRef keeps the host's changes interface valid for this call.
    let count = unsafe { changes.getParameterCount() };
    for (index, cursor) in (0..count).zip(cursors) {
        // SAFETY: Each index is within the reported count. The host lends
        // the resulting queue for the duration of this process call.
        let Some(queue) = (unsafe { ComRef::from_raw(changes.getParameterData(index)) }) else {
            continue;
        };
        // SAFETY: These accessors take only the live borrowed queue.
        let (id, points) = unsafe { (queue.getParameterId(), queue.getPointCount()) };
        let boundary = advance_queue(state, id, cursor, at, n, |index| {
            if !(0..points).contains(&index) {
                return None;
            }
            let mut offset = 0;
            let mut value = 0.0;
            // SAFETY: The cursor is nonnegative and below the point count.
            // Both output slots are local and valid for this call.
            let status = unsafe { queue.getPoint(index, &raw mut offset, &raw mut value) };
            (status == kResultOk).then_some((offset, value))
        });
        next = next.min(boundary);
    }
    next
}

// Some effects smooth controls over the block or retune one delay per block.
// Invalid automation must not split their render into additional blocks.
fn advance_queue(
    state: &State,
    id: u32,
    cursor: &mut i32,
    at: usize,
    n: usize,
    mut point: impl FnMut(i32) -> Option<(i32, f64)>,
) -> usize {
    if id as usize >= state.len() {
        return n;
    }
    // Some hosts deliver setup changes as a last-sample point. Apply
    // the final valid choice to the whole block, never split the audio.
    let setup = state.desc.setup_parameter() == Some(id as usize);
    let mut choice = None;
    while let Some((offset, value)) = point(*cursor) {
        if value.is_finite() && (n == 0 || (0..n).contains(&(offset as usize))) {
            if setup {
                choice = Some(value);
            } else if n > 0 && offset as usize > at {
                return offset as usize;
            } else {
                state.set(id, value);
            }
        }
        *cursor += 1;
    }
    if let Some(value) = choice {
        state.queue_setup(id as usize, value);
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use airwindows_dsp::CATALOG;

    #[test]
    fn delayed_echoes_do_not_undo_a_later_latency_notification() {
        let desc = CATALOG.iter().find(|d| d.name == "Madoggy").unwrap();
        let state = State::new(desc);
        let id = desc.setup_parameter().unwrap() as u32;
        let flush = |value| {
            advance_queue(&state, id, &mut 0, 0, 0, |i| (i == 0).then_some((0, value)));
        };
        assert_eq!(state.receive_setup(1.0), kResultOk);
        assert_eq!(state.receive_setup(0.0), kResultOk);
        flush(1.0);
        assert_eq!(state.latency(48_000.0), 0);
        flush(0.0);
        flush(1.0);
        assert_eq!(state.latency(48_000.0), 84);
        assert_eq!(state.receive_setup(0.0), kResultOk);
        state.disconnect();
        flush(1.0);
        assert_eq!(state.latency(48_000.0), 84);
    }

    #[test]
    fn setup_changes_cannot_split_audio() {
        let desc = CATALOG.iter().find(|d| d.name == "Madoggy").unwrap();
        let state = State::new(desc);
        let id = desc.setup_parameter().unwrap() as u32;
        assert_eq!(state.latency(48_000.0), 80);
        for n in [0, 256] {
            let points = [(0, 0.0), (3, 1.0)];
            let end = advance_queue(&state, id, &mut 0, 0, n, |i| {
                points.get(i as usize).copied()
            });
            assert_eq!(end, n);
            assert_eq!(state.latency(48_000.0), 84);
            state.set(id, 0.0);
            assert_eq!(state.latency(48_000.0), 0);
        }
    }

    #[test]
    fn invalid_automation_never_splits_a_block_or_masks_the_next_point() {
        let state = State::new(&CATALOG[0]);
        let bypass = state.bypass_id();
        let points = [(-1, 1.0), (3, f64::NAN), (6, 0.0), (6, 1.0), (8, 0.0)];
        let point = |i: i32| points.get(i as usize).copied();
        let mut cursor = 0;
        assert_eq!(advance_queue(&state, u32::MAX, &mut cursor, 0, 8, point), 8);
        assert_eq!(advance_queue(&state, bypass, &mut cursor, 0, 8, point), 6);
        assert_eq!(state.get(bypass), 0.0);
        assert_eq!(advance_queue(&state, bypass, &mut cursor, 6, 8, point), 8);
        assert_eq!(state.get(bypass), 1.0);
        assert_eq!(cursor as usize, points.len());
        assert_eq!(advance_queue(&state, bypass, &mut 0, 0, 0, point), 0);
        assert_eq!(state.get(bypass), 0.0);
    }
}
