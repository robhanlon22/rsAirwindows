//! VST3 processor lifecycle and sample-offset automation.
mod audio;

use audio::{Audio, precision};
use std::sync::atomic::{AtomicU64, Ordering};

use airwindows_dsp::Descriptor;
use atomic_refcell::AtomicRefCell;
use vst3::Steinberg::Vst::{
    BusDirection, BusDirections, BusDirections_, BusInfo, BusInfo_, BusType, BusTypes_,
    IAudioProcessor, IAudioProcessorTrait, IComponent, IComponentTrait, IConnectionPoint,
    IConnectionPointTrait, IMessage, IParamValueQueue, IParamValueQueueTrait, IParameterChanges,
    IParameterChangesTrait, IProcessContextRequirements, IProcessContextRequirementsTrait, IoMode,
    MediaType, MediaTypes_, ProcessData, ProcessSetup, RoutingInfo, SpeakerArr, SpeakerArrangement,
    kInfiniteTail,
};
use vst3::Steinberg::{
    FUnknown, IBStream, IPluginBaseTrait, TBool, TUID, int32, kInvalidArgument, kNotImplemented,
    kResultFalse, kResultOk, kResultTrue, tresult, uint32,
};
use vst3::{Class, ComRef};

use crate::{
    Role,
    engine::{Buses, Cursor, Engine, Track},
    state::{Presets, State},
    wide,
};

// Limit memory reserved from the host-provided maximum block length.
const MAX_BLOCK_FRAMES: i32 = 1_048_576;

pub(crate) struct Processor {
    desc: &'static Descriptor,
    presets: Presets,
    sample_rate: AtomicU64,
    engine: AtomicRefCell<Engine>,
    meter: Option<crate::setup::meter::Sender>,
}

impl Processor {
    #[cfg(test)]
    pub(crate) fn new(desc: &'static Descriptor) -> Self {
        Self::with_editor(desc, None)
    }

    pub(crate) fn with_editor(
        desc: &'static Descriptor,
        editor: Option<airwindows_panel::Factory>,
    ) -> Self {
        let mut engine = Engine::new(desc);
        engine.feed = airwindows_panel::Factory::stream(editor, desc);
        let meter = engine.feed.clone().map(crate::setup::meter::Sender::new);
        Self {
            desc,
            meter,
            presets: Presets::new(desc),
            sample_rate: AtomicU64::new(44_100.0_f64.to_bits()),
            engine: AtomicRefCell::new(engine),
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

// Only metered consoles need replies. Release both sides of the connection
// on disconnect, including when the host closes the editor during playback.
impl IConnectionPointTrait for Processor {
    unsafe fn connect(&self, other: *mut IConnectionPoint) -> tresult {
        let Some(meter) = &self.meter else {
            return kResultOk;
        };
        // SAFETY: A successful VST3 connection provides a live peer.
        let Some(peer) = (unsafe { ComRef::from_raw(other) }) else {
            return kInvalidArgument;
        };
        meter.connection.connect(peer.to_com_ptr())
    }
    unsafe fn disconnect(&self, other: *mut IConnectionPoint) -> tresult {
        self.presets.latest().disconnect();
        if let Some(meter) = &self.meter {
            meter.close();
            return meter.connection.disconnect(other);
        }
        kResultOk
    }
    unsafe fn notify(&self, message: *mut IMessage) -> tresult {
        // SAFETY: The peer owns the message throughout this callback.
        let Some(message) = (unsafe { ComRef::from_raw(message) }) else {
            return kInvalidArgument;
        };
        if let Some(meter) = &self.meter {
            return meter.notify(message);
        }
        crate::setup::receive(self.presets.latest(), message)
    }
}

impl IPluginBaseTrait for Processor {
    unsafe fn initialize(&self, context: *mut FUnknown) -> tresult {
        if let Some(meter) = &self.meter {
            // SAFETY: The borrowed context is live throughout initialize.
            let host = unsafe { ComRef::from_raw(context) };
            meter
                .connection
                .initialize(host.and_then(|c| c.cast::<vst3::Steinberg::Vst::IHostApplication>()));
        }
        kResultOk
    }
    unsafe fn terminate(&self) -> tresult {
        if let Some(meter) = &self.meter {
            meter.close();
            meter.connection.terminate();
        }
        kResultOk
    }
}

fn valid_bus(media: MediaType, dir: BusDirection, index: i32) -> bool {
    media == MediaTypes_::kAudio as int32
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
        unsafe { out.write(Role::Controller.id(self.desc.key)) };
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
            name: wide(if dir == BusDirections_::kInput as int32 {
                "Input"
            } else {
                "Output"
            }),
            busType: BusTypes_::kMain as BusType,
            flags: BusInfo_::BusFlags_::kDefaultActive as uint32,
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
        active: TBool,
    ) -> tresult {
        if !valid_bus(media, dir, index) {
            return kInvalidArgument;
        }
        let Ok(mut engine) = self.engine.try_borrow_mut() else {
            return kResultFalse;
        };
        let buses = engine.buses.get_or_insert_default();
        if dir == BusDirections_::kInput as int32 {
            buses.input = active != 0;
        } else {
            buses.output = active != 0;
        }
        kResultOk
    }

    unsafe fn setActive(&self, active: TBool) -> tresult {
        let Ok(mut engine) = self.engine.try_borrow_mut() else {
            return kResultFalse;
        };
        if active == 0 {
            engine.deactivate();
        } else if !engine.activate(self.desc) {
            return kResultFalse;
        }
        kResultOk
    }

    unsafe fn setState(&self, stream: *mut IBStream) -> tresult {
        self.presets.publish(|next| {
            // SAFETY: Forward the borrowed stream only during this host call.
            unsafe { next.load(stream) }
        })
    }

    unsafe fn getState(&self, stream: *mut IBStream) -> tresult {
        // SAFETY: Forward the borrowed host stream only for this callback.
        unsafe { self.presets.latest().save(stream) }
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
        if !valid_bus(MediaTypes_::kAudio as int32, dir, index) || out.is_null() {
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
        self.presets.latest().latency(rate)
    }

    unsafe fn setupProcessing(&self, setup: *mut ProcessSetup) -> tresult {
        if !setup.is_aligned() {
            return kInvalidArgument;
        }
        // SAFETY: The host supplies initialized setup data during this call.
        let Some(setup) = (unsafe { setup.as_ref() }) else {
            return kInvalidArgument;
        };
        let Some(precision) = precision(setup.symbolicSampleSize) else {
            return kResultFalse;
        };
        if !(44_100.0..=192_000.0).contains(&setup.sampleRate)
            || !(1..=MAX_BLOCK_FRAMES).contains(&setup.maxSamplesPerBlock)
        {
            return kResultFalse;
        }
        let Ok(mut engine) = self.engine.try_borrow_mut() else {
            return kResultFalse;
        };
        let latency = self.desc.max_latency_at(setup.sampleRate);
        if !engine.setup(
            setup.sampleRate,
            setup.maxSamplesPerBlock as usize,
            latency,
            precision,
        ) {
            return kResultFalse;
        }
        self.sample_rate
            .store(setup.sampleRate.to_bits(), Ordering::Relaxed);
        kResultOk
    }

    unsafe fn setProcessing(&self, active: TBool) -> tresult {
        let Ok(mut engine) = self.engine.try_borrow_mut() else {
            return kResultFalse;
        };
        let ok = if active == 0 {
            engine.stop()
        } else {
            engine.ready()
        };
        if ok { kResultOk } else { kResultFalse }
    }

    unsafe fn process(&self, data: *mut ProcessData) -> tresult {
        if !data.is_aligned() {
            return kInvalidArgument;
        }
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
        // SAFETY: VST3 supplies live bus and channel arrays for this
        // call. The audio buffers may alias, but cannot alias our engine.
        let Ok(audio) = (unsafe { Audio::read(data, &mut engine, n) }) else {
            return kInvalidArgument;
        };
        // Reject an inactive or failed processor before committing any
        // automation. Parameter-only flushes remain valid while stopped.
        if audio.is_some() && !engine.ready() {
            return kResultFalse;
        }
        // A preset arriving while we consume host queues belongs to the
        // next call, even if there are more automation boundaries in this one.
        let state = self.presets.begin_block(&mut engine.preset);
        // SAFETY: The optional queue and its points belong to this process call.
        let changes = unsafe { ComRef::from_raw(data.inputParameterChanges) };
        // SAFETY: The host lends at most one queue per parameter.
        let count = changes.map_or(0, |c| unsafe { c.getParameterCount() }.max(0) as usize);
        let count = count.min(engine.cursors.len());
        engine.cursors[..count].fill((Cursor::Start, None));
        let mut queues = Queues {
            changes,
            last: None,
        };
        let mut at = 0;
        loop {
            let end = queues.advance(state, &mut engine.cursors[..count], at, n);
            if audio.is_some() && !engine.render(state, at..end, n) {
                return kResultFalse;
            }
            if end >= n {
                break;
            }
            at = end;
        }
        if let Some(audio) = audio {
            audio.write(&engine);
            // Once a host has used both defaults, a later activation call
            // for one bus must leave the other bus running.
            engine.buses.get_or_insert(Buses::STEREO);
        }
        kResultOk
    }

    unsafe fn getTailSamples(&self) -> u32 {
        let rate = f64::from_bits(self.sample_rate.load(Ordering::Relaxed));
        self.desc.tail_at(rate).unwrap_or(kInfiniteTail)
    }
}

impl IProcessContextRequirementsTrait for Processor {
    unsafe fn getProcessContextRequirements(&self) -> u32 {
        0
    }
}

// Keep at most one borrowed queue on the stack. It cannot escape the
// process call or survive a swap of the host's IParameterChanges.
struct Queues<'call> {
    changes: Option<ComRef<'call, IParameterChanges>>,
    last: Option<(usize, ComRef<'call, IParamValueQueue>)>,
}

impl<'call> Queues<'call> {
    fn get(&mut self, index: usize) -> Option<ComRef<'call, IParamValueQueue>> {
        if let Some((last_index, queue)) = self.last
            && last_index == index
        {
            return Some(queue);
        }
        // SAFETY: The caller iterates up to the host's reported count.
        // Each returned queue remains borrowed for this process call.
        let queue = unsafe { ComRef::from_raw(self.changes?.getParameterData(index as i32)) }?;
        self.last = Some((index, queue));
        Some(queue)
    }

    /// Apply all points at this sample and find the next boundary. Each queue
    /// cursor advances monotonically, including duplicate sample offsets.
    fn advance(&mut self, state: &State, cursors: &mut [Track], at: usize, n: usize) -> usize {
        let mut next = n;
        for (index, track) in cursors.iter_mut().enumerate() {
            *track = read_queue(
                state,
                track.0,
                at,
                n,
                || self.get(index),
                |queue| {
                    // SAFETY: These accessors take only the live borrowed queue.
                    unsafe { (queue.getParameterId(), queue.getPointCount()) }
                },
                |queue, i| {
                    let mut offset = 0;
                    let mut value = 0.0;
                    // SAFETY: i is within the reported point count, and the
                    // two local output slots are valid throughout the call.
                    let status = unsafe { queue.getPoint(i, &raw mut offset, &raw mut value) };
                    (status == kResultOk).then_some((offset, value))
                },
            );
            if let Cursor::Pending {
                offset,
                start,
                value,
                continuous,
                ..
            } = track.0
            {
                next = next.min(if continuous && start != value {
                    at + 1
                } else {
                    offset
                });
            }
        }
        // Do all host calls before publishing. A state save from getPoint
        // must see the last complete set and must never wait for itself.
        if cursors.iter().any(|t| t.1.is_some()) {
            state.revision.publish(|| {
                for &(_, update) in cursors.iter() {
                    apply(state, update);
                }
            });
        }
        next
    }
}

fn apply(state: &State, update: Option<(u32, f64)>) {
    if let Some((id, value)) = update {
        if state.desc.setup_parameter() == Some(id as usize) {
            state.queue_setup(id as usize, value);
        } else {
            state.set(id, value);
        }
    }
}

fn interpolate(cursor: Cursor, at: usize) -> Track {
    let Cursor::Pending {
        id,
        start,
        origin,
        value,
        offset,
        continuous: true,
        ..
    } = cursor
    else {
        return (cursor, None);
    };
    let fraction = (at + 1 - origin) as f64 / (offset + 1 - origin) as f64;
    (cursor, Some((id, start + (value - start) * fraction)))
}

// Consume every point at most once. Keep one extra continuous endpoint
// to resolve duplicate offsets *before* interpolating toward the winner.
// Discrete queues use sample-and-hold, including bypass. A setup change
// applies to the entire callback, even when sent as a last-sample point.
fn read_queue<Q>(
    state: &State,
    cursor: Cursor,
    at: usize,
    n: usize,
    borrow: impl FnOnce() -> Option<Q>,
    metadata: impl FnOnce(&Q) -> (u32, i32),
    mut point: impl FnMut(&Q, i32) -> Option<(i32, f64)>,
) -> Track {
    let (queue, id, points, first, mut current, mut future) = match cursor {
        Cursor::Start => {
            let Some(queue) = borrow() else {
                return (Cursor::Done, None);
            };
            let (id, points) = metadata(&queue);
            if id as usize >= state.len() {
                return (Cursor::Done, None);
            }
            (Some(queue), id, points, 0, None, None)
        }
        Cursor::Pending { offset, .. } if at < offset => return interpolate(cursor, at),
        Cursor::Pending {
            id,
            points,
            index,
            offset,
            value,
            lookahead,
            ..
        } => {
            if index + 1 == points && lookahead.is_none() {
                return (Cursor::Done, Some((id, value)));
            }
            (
                borrow(),
                id,
                points,
                index + 1,
                Some((offset, value)),
                lookahead,
            )
        }
        Cursor::Done => return (Cursor::Done, None),
    };
    let setup = state.desc.setup_parameter() == Some(id as usize);
    let continuous = id != state.bypass_id() && state.desc.menu_steps(id as usize) == 0;
    let mut last = first - 1;
    let mut lookahead = None;
    if let Some(queue) = queue {
        for index in first..points {
            last = index;
            let Some((offset, value)) = point(&queue, index) else {
                continue;
            };
            let offset = offset as usize;
            if !value.is_finite() || (n > 0 && offset >= n) {
                continue;
            }
            let value = value.clamp(0., 1.);
            if setup || n == 0 || offset <= at {
                current = Some((offset, value));
            } else if future.is_some_and(|(end, _)| offset > end) {
                lookahead = Some((offset, value));
                break;
            } else {
                future = Some((offset, value));
                if !continuous {
                    break;
                }
            }
        }
    }
    let update = current.map(|(_, value)| (id, value));
    let Some((offset, value)) = future else {
        return (Cursor::Done, update);
    };
    let (origin, start) = current.map_or_else(|| (0, state.normalized(id)), |(i, v)| (i + 1, v));
    let next = Cursor::Pending {
        id,
        points,
        index: last,
        offset,
        value,
        start,
        origin,
        continuous,
        lookahead,
    };
    if current.is_none() {
        interpolate(next, at)
    } else {
        (next, update)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use airwindows_catalog::CATALOG;
    use std::ptr::null_mut;
    use vst3::Steinberg::Vst::{
        AudioBusBuffers, AudioBusBuffers__type0, ProcessModes_, SymbolicSampleSizes_,
    };

    #[test]
    fn process_respects_setup_precision_and_active_buses() {
        for explicit in [false, true] {
            exercise_bus_changes(explicit);
        }
    }

    fn exercise_bus_changes(explicit: bool) {
        let desc = &airwindows_validation::fixtures::DELAY;
        let processor = Processor::new(desc);
        let state = processor.presets.latest();
        state.set(state.bypass_id(), 1.0);
        let mut setup = ProcessSetup {
            processMode: ProcessModes_::kRealtime as int32,
            symbolicSampleSize: SymbolicSampleSizes_::kSample32 as int32,
            maxSamplesPerBlock: 4,
            sampleRate: 48_000.0,
        };
        let mut left = [0.25, 0.5, 0.75, 1.0];
        let mut right = [-0.25, -0.5, -0.75, -1.0];
        let mut channels = [left.as_mut_ptr(), right.as_mut_ptr()];
        let table = channels.as_mut_ptr();
        let mut input = AudioBusBuffers {
            numChannels: 2,
            silenceFlags: 0,
            __field0: AudioBusBuffers__type0 {
                channelBuffers64: table,
            },
        };
        let mut output = input;
        let mut data = ProcessData {
            processMode: setup.processMode,
            symbolicSampleSize: SymbolicSampleSizes_::kSample64 as int32,
            numSamples: 4,
            numInputs: 1,
            numOutputs: 1,
            inputs: &raw mut input,
            outputs: &raw mut output,
            inputParameterChanges: null_mut(),
            outputParameterChanges: null_mut(),
            inputEvents: null_mut(),
            outputEvents: null_mut(),
            processContext: null_mut(),
        };
        let audio = MediaTypes_::kAudio as int32;
        let ins = BusDirections_::kInput as int32;
        let outs = BusDirections_::kOutput as int32;
        // SAFETY: Both buses share live in-place f64 storage matching ProcessData.
        // The disabled input can be omitted, and a flush has no audio channels.
        unsafe {
            // Byte-shifted pointers must be rejected before Rust borrows
            // the setup, process data, bus, channel table or sample slice.
            let bad_setup = (&raw mut setup).wrapping_byte_add(1);
            assert_eq!(processor.setupProcessing(bad_setup), kInvalidArgument);
            assert_eq!(processor.setupProcessing(&raw mut setup), kResultOk);
            if explicit {
                assert_eq!(processor.activateBus(audio, ins, 0, 1), kResultOk);
                assert_eq!(processor.activateBus(audio, outs, 0, 1), kResultOk);
            }
            assert_eq!(processor.setActive(1), kResultOk);
            // An active instance keeps its rate, precision and capacity even
            // before setProcessing. Deactivation permits the next setup.
            let mut change = ProcessSetup {
                sampleRate: 192_000.0,
                symbolicSampleSize: data.symbolicSampleSize,
                maxSamplesPerBlock: 1,
                ..setup
            };
            assert_eq!(processor.setupProcessing(&raw mut change), kResultFalse);
            assert_eq!(
                processor.sample_rate.load(Ordering::Relaxed),
                48_000_f64.to_bits()
            );
            assert_eq!(processor.engine.try_borrow().unwrap().left.len(), 4);
            assert_eq!(processor.process(&raw mut data), kInvalidArgument);
            assert_eq!(left, [0.25, 0.5, 0.75, 1.0]);
            assert_eq!(processor.setActive(0), kResultOk);

            setup.symbolicSampleSize = data.symbolicSampleSize;
            assert_eq!(processor.setupProcessing(&raw mut setup), kResultOk);
            let mut empty_input = AudioBusBuffers {
                numChannels: 0,
                ..input
            };
            let mut empty_output = empty_input;
            let mut flush = ProcessData {
                inputs: &raw mut empty_input,
                outputs: &raw mut empty_output,
                ..data
            };
            assert_eq!(processor.process(&raw mut flush), kResultOk);
            assert_eq!(processor.process(&raw mut data), kResultFalse);
            assert_eq!(processor.setProcessing(1), kResultFalse);
            assert_eq!(processor.setActive(1), kResultOk);
            assert_eq!(processor.setProcessing(1), kResultOk);
            assert_eq!(
                processor.process((&raw mut data).wrapping_byte_add(1)),
                kInvalidArgument
            );
            let mut bad_samples = [channels[0], channels[1].wrapping_byte_add(1)];
            let mut bad_table = AudioBusBuffers {
                __field0: AudioBusBuffers__type0 {
                    channelBuffers64: table.wrapping_byte_add(1),
                },
                ..input
            };
            let mut bad_channel = AudioBusBuffers {
                __field0: AudioBusBuffers__type0 {
                    channelBuffers64: bad_samples.as_mut_ptr(),
                },
                ..input
            };
            for bus in [
                (&raw mut input).wrapping_byte_add(1),
                &raw mut bad_table,
                &raw mut bad_channel,
            ] {
                let mut bad_in = ProcessData {
                    inputs: bus,
                    ..data
                };
                let mut bad_out = ProcessData {
                    outputs: bus,
                    ..data
                };
                assert_eq!(processor.process(&raw mut bad_in), kInvalidArgument);
                assert_eq!(processor.process(&raw mut bad_out), kInvalidArgument);
            }
            assert_eq!(left, [0.25, 0.5, 0.75, 1.0]);
            assert_eq!(right, [-0.25, -0.5, -0.75, -1.0]);
            let activity = allocation_counter::measure(|| {
                assert_eq!(processor.process(&raw mut data), kResultOk);
            });
            assert_eq!(activity, allocation_counter::AllocationInfo::default());
            assert_eq!(left, [0.0, 0.0, 0.25, 0.5]);
            assert_eq!(right, [0.0, 0.0, -0.25, -0.5]);

            // A disabled input feeds silence but still lets the delayed dry
            // signal from the previous block reach the output.
            assert_eq!(processor.activateBus(audio, ins, 0, 0), kResultOk);
            data.numInputs = 0;
            data.inputs = null_mut();
            assert_eq!(processor.process(&raw mut data), kResultOk);
            assert_eq!(left, [0.75, 1.0, 0.0, 0.0]);
            assert_eq!(right, [-0.75, -1.0, 0.0, 0.0]);

            assert_eq!(processor.activateBus(audio, outs, 0, 0), kResultOk);
            assert_eq!(processor.process(&raw mut data), kResultOk);
            assert_eq!(left, [0.75, 1.0, 0.0, 0.0]);
            assert_eq!(right, [-0.75, -1.0, 0.0, 0.0]);

            // Restore both buses. Doubles outside float range can pass
            // through the dry delay. Invalid and subnormal values cannot.
            assert_eq!(processor.activateBus(audio, outs, 0, 1), kResultOk);
            assert_eq!(processor.activateBus(audio, ins, 0, 1), kResultOk);
            data.numInputs = 1;
            data.inputs = &raw mut input;
            left.copy_from_slice(&[f64::NAN, -0., f64::MAX, f64::MIN_POSITIVE]);
            right.copy_from_slice(&[
                f64::INFINITY,
                f64::from_bits(1),
                -f64::MAX,
                -f64::MIN_POSITIVE,
            ]);
            assert_eq!(processor.process(&raw mut data), kResultOk);
            assert_eq!(left.map(f64::to_bits), [0; 4]);
            assert_eq!(right.map(f64::to_bits), [0; 4]);
            assert_eq!(processor.process(&raw mut data), kResultOk);
            assert_eq!(left, [f64::MAX, f64::MIN_POSITIVE, 0., 0.]);
            assert_eq!(right, [-f64::MAX, -f64::MIN_POSITIVE, 0., 0.]);
        }
    }

    fn advance_queue<Q>(
        state: &State,
        cursor: Cursor,
        at: usize,
        n: usize,
        borrow: impl FnOnce() -> Option<Q>,
        metadata: impl FnOnce(&Q) -> (u32, i32),
        point: impl FnMut(&Q, i32) -> Option<(i32, f64)>,
    ) -> Cursor {
        let (next, update) = read_queue(state, cursor, at, n, borrow, metadata, point);
        apply(state, update);
        next
    }

    fn scan(
        state: &State,
        id: u32,
        cursor: Cursor,
        count: i32,
        at: usize,
        n: usize,
        mut read: impl FnMut(i32) -> Option<(i32, f64)>,
    ) -> Cursor {
        advance_queue(
            state,
            cursor,
            at,
            n,
            || Some(()),
            |()| (id, count),
            |(), i| read(i),
        )
    }

    #[test]
    fn continuous_queues_use_the_implicit_endpoint_and_the_last_duplicate() {
        let desc = CATALOG.iter().find(|d| d.name == "EveryTrim").unwrap();
        let state = State::new(desc);
        let points = [
            (2, 0.5),
            (2, 0.875),
            (3, 0.875),
            (4, 0.125),
            (5, f64::NAN),
            (7, 0.5),
        ];
        let expected = [0.625, 0.75, 0.875, 0.875, 0.125, 0.25, 0.375, 0.5];
        let mut cursor = Cursor::Start;
        let mut reads = [0; 6];
        let activity = allocation_counter::measure(|| {
            for (at, x) in expected.into_iter().enumerate() {
                cursor = scan(&state, 4, cursor, 6, at, 8, |i| {
                    reads[i as usize] += 1;
                    Some(points[i as usize])
                });
                assert_eq!(state.normalized(4), x);
            }
        });
        assert_eq!(activity.count_total, 0);
        assert_eq!(reads, [1; 6]);
        assert!(matches!(cursor, Cursor::Done));
        // Preserve more precision than the f32 value used in the DSP.
        let initial = 0.5_f64.next_up().next_up();
        state.set(4, initial);
        scan(&state, 4, Cursor::Start, 1, 0, 2, |_| Some((1, 0.5)));
        assert_eq!(state.normalized(4), 0.5_f64.next_up());
        scan(&state, 4, Cursor::Start, 6, 0, 0, |i| {
            Some(points[i as usize])
        });
        assert_eq!(state.normalized(4), 0.5);
    }

    #[test]
    fn delayed_echoes_do_not_undo_a_later_latency_notification() {
        let desc = CATALOG.iter().find(|d| d.name == "Madoggy").unwrap();
        let state = State::new(desc);
        let id = desc.setup_parameter().unwrap() as u32;
        let flush = |value| {
            scan(&state, id, Cursor::Start, 1, 0, 0, |_| Some((0, value)));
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
            let end = scan(&state, id, Cursor::Start, points.len() as i32, 0, n, |i| {
                Some(points[i as usize])
            });
            assert!(matches!(end, Cursor::Done));
            assert_eq!(state.latency(48_000.0), 84);
            state.set(id, 0.0);
            assert_eq!(state.latency(48_000.0), 0);
        }
    }

    #[test]
    fn future_changes_wait_for_their_offset_without_reading_a_point_twice() {
        let state = State::new(&CATALOG[0]);
        let bypass = state.bypass_id();
        let mut cursor = Cursor::Start;
        let points = [(2, 1.0), (7, 0.499_999_999)];
        let mut reads = [0; 2];
        let mut borrows = 0;
        let mut headers = 0;
        for (at, expected) in [(0, 0.0), (2, 1.0), (3, 1.0), (7, 0.0)] {
            cursor = advance_queue(
                &state,
                cursor,
                at,
                8,
                || {
                    borrows += 1;
                    Some(())
                },
                |()| {
                    headers += 1;
                    (bypass, 2)
                },
                |(), i| {
                    reads[i as usize] += 1;
                    Some(points[i as usize])
                },
            );
            assert_eq!(state.get(bypass), expected, "frame {at}");
        }
        assert!(matches!(cursor, Cursor::Done));
        assert_eq!(reads, [1, 1]);
        assert_eq!((borrows, headers), (2, 1));
    }

    #[test]
    fn a_duplicate_at_the_last_frame_still_wins() {
        let state = State::new(&CATALOG[0]);
        let id = state.bypass_id();
        let point = |i| Some((7, if i == 0 { 0.0 } else { 1.0 }));
        let cursor = scan(&state, id, Cursor::Start, 2, 0, 8, point);
        assert_eq!(state.get(id), 0.);
        assert!(matches!(
            scan(&state, id, cursor, 2, 7, 8, point),
            Cursor::Done
        ));
        assert_eq!(state.get(id), 1.);
    }

    #[test]
    fn a_lost_queue_does_not_cancel_a_value_already_read() {
        let state = State::new(&CATALOG[0]);
        let id = state.bypass_id();
        let cursor = scan(&state, id, Cursor::Start, 2, 0, 8, |_| Some((2, 1.)));
        let end = advance_queue(
            &state,
            cursor,
            2,
            8,
            || None::<()>,
            |()| unreachable!(),
            |(), _| unreachable!(),
        );
        assert!(matches!(end, Cursor::Done));
        assert_eq!(state.get(id), 1.);
    }

    #[test]
    fn invalid_automation_never_splits_a_block_or_masks_the_next_point() {
        let state = State::new(&CATALOG[0]);
        let bypass = state.bypass_id();
        let points = [
            Some((-1, 1.0)),
            Some((3, f64::NAN)),
            Some((6, 0.0)),
            None, // Failed getPoint must not hide the next valid change.
            Some((6, 1.0)),
            Some((8, 0.0)),
        ];
        let count = points.len() as i32;
        let point = |i: i32| points[i as usize];
        let skip = scan(&state, u32::MAX, Cursor::Start, count, 0, 8, point);
        assert!(matches!(skip, Cursor::Done));
        let pending = scan(&state, bypass, Cursor::Start, count, 0, 8, point);
        assert!(matches!(pending, Cursor::Pending { offset: 6, .. }));
        assert_eq!(state.get(bypass), 0.0);
        let end = scan(&state, bypass, pending, count, 6, 8, point);
        assert!(matches!(end, Cursor::Done));
        assert_eq!(state.get(bypass), 1.0);
        let flush = scan(&state, bypass, Cursor::Start, count, 0, 0, point);
        assert!(matches!(flush, Cursor::Done));
        assert_eq!(state.get(bypass), 0.0);
    }
}
