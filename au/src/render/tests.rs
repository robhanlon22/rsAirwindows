//! A pull counter catches duplicate work even for effects that return silence.
use super::*;
use objc2_core_audio_types::{AudioTimeStampFlags, SMPTETime, SMPTETimeFlags, SMPTETimeType};
use std::cell::Cell;

thread_local! {
    static PULLS: Cell<u32> = const { Cell::new(0) };
    static FAILURE: Cell<i32> = const { Cell::new(0) };
}

extern "C" fn input(
    _: *mut c_void,
    _: *mut Flags,
    _: *const AudioTimeStamp,
    _: u32,
    _: u32,
    _: *mut AudioBufferList,
) -> i32 {
    // The unit's own input buffers are already silent.
    PULLS.set(PULLS.get() + 1);
    FAILURE.replace(0)
}

const START: AudioTimeStamp = AudioTimeStamp {
    mSampleTime: 0.0,
    mHostTime: 0,
    mRateScalar: 0.0,
    mWordClockTime: 0,
    mSMPTETime: SMPTETime {
        mSubframes: 0,
        mSubframeDivisor: 0,
        mCounter: 0,
        mType: SMPTETimeType::Type24,
        mFlags: SMPTETimeFlags::empty(),
        mHours: 0,
        mMinutes: 0,
        mSeconds: 0,
        mFrames: 0,
    },
    mFlags: AudioTimeStampFlags::SampleTimeValid,
    mReserved: 0,
};

fn setup() -> (Plugin, Kernel, Setup) {
    let unit = crate::fixtures::stereo();
    let desc = unit.desc;
    let mut setup = Setup::default();
    setup.set_source(Source::Callback(Handler {
        function: input,
        context: null_mut(),
    }));
    PULLS.set(0);
    FAILURE.set(0);
    (unit, Kernel::new(desc, 8, setup.rates[1]), setup)
}

fn buffers() -> List {
    List {
        count: 2,
        buffers: [AudioBuffer {
            mNumberChannels: 1,
            mDataByteSize: 0,
            mData: null_mut(),
        }; 2],
    }
}

fn render_at(unit: &Plugin, sample_time: f64, frames: u32) -> i32 {
    render_bus(unit, 0, sample_time, frames)
}

fn render_bus(unit: &Plugin, bus: u32, sample_time: f64, frames: u32) -> i32 {
    let stamp = AudioTimeStamp {
        mSampleTime: sample_time,
        ..START
    };
    let mut list = buffers();
    // SAFETY: The timestamp and two-channel buffer list survive the call.
    unsafe {
        render(
            unit,
            None,
            Some(NonNull::from(&stamp)),
            bus,
            frames,
            Some(NonNull::from(&mut list).cast()),
        )
    }
}

#[test]
fn wet_bypass_cached_and_reset_paths_reuse_storage() -> Status {
    use crate::kernel::MAX_CHANGES;
    use allocation_counter::{AllocationInfo, measure};

    let (unit, _, config) = setup();
    *unit.setup.borrow_mut() = config;
    unit.initialize()?;
    let events: Vec<_> = (1..=MAX_CHANGES as u32)
        .rev()
        .map(|i| crate::schedule::event(i, (i % 2) as f32))
        .collect();
    let activity = measure(|| {
        for bypass in [false, true] {
            unit.controls.current().bypass.store(bypass, Relaxed);
            assert_eq!(crate::schedule::submit(&unit, &events), 0);
            for _ in 0..2 {
                assert_eq!(render_at(&unit, 0.0, MAX_CHANGES as u32 + 1), 0);
            }
            assert_eq!(crate::reset(&unit, 0, 0), 0);
        }
    });
    assert_eq!(activity, AllocationInfo::default());
    assert_eq!(PULLS.get(), 2);
    Ok(())
}

#[test]
fn a_new_pull_starts_without_the_previous_output_silence_hint() -> Status {
    let (_, mut kernel, config) = setup();
    let mut list = buffers();
    let request = Request {
        time: NonNull::from(&START),
        data: NonNull::from(&mut list).cast(),
        frames: 8,
        channels: 2,
    };
    let mut flags =
        Flags::UnitRenderAction_OutputIsSilence | Flags::UnitRenderAction_DoNotCheckRenderArgs;
    request.pull(&config, &mut flags, &mut kernel)?;
    assert_eq!(flags, Flags::UnitRenderAction_DoNotCheckRenderArgs);
    Ok(())
}

#[test]
fn misaligned_render_arguments_are_rejected_before_notification() -> Status {
    let (unit, _, config) = setup();
    *unit.setup.borrow_mut() = config;
    unit.initialize()?;
    let mut list = buffers();
    let time = NonNull::from(&START);
    let data = NonNull::from(&mut list).cast::<AudioBufferList>();
    // SAFETY: The backing objects are live. Each misaligned pointer is a
    // rejected argument and must never be dereferenced or sent to a callback.
    unsafe {
        for (stamp, output) in [(time.byte_add(1), data), (time, data.byte_add(1))] {
            assert_eq!(
                render(&unit, None, Some(stamp), 0, 8, Some(output)),
                au::kAudioUnitErr_InvalidParameter
            );
        }
    }
    assert_eq!(PULLS.get(), 0);
    Ok(())
}

#[test]
fn rejected_output_never_advances_the_input_callback() -> Status {
    let (unit, mut kernel, mut config) = setup();
    let mut short = [0.0_f32; 7];
    let mut list = buffers();
    let mut run = |list: &mut List, setup: &Setup| {
        Request {
            time: NonNull::from(&START),
            data: NonNull::from(list).cast(),
            frames: 8,
            channels: 2,
        }
        .run(
            &unit,
            setup,
            &mut kernel,
            &mut Flags::empty(),
            Operation::Render(0),
        )
    };
    let invalid = Err(au::kAudioUnitErr_FormatNotSupported);
    list.count = 1;
    assert_eq!(run(&mut list, &config), invalid);
    list.count = 2;
    list.buffers[1].mNumberChannels = 2;
    assert_eq!(run(&mut list, &config), invalid);
    list.buffers[1].mNumberChannels = 1;
    list.buffers[1].mData = short.as_mut_ptr().cast();
    list.buffers[1].mDataByteSize = size_of_val(&short) as u32;
    assert_eq!(run(&mut list, &config), invalid);
    list = buffers();
    config.allocate[1] = false;
    assert_eq!(run(&mut list, &config), invalid);
    assert_eq!(PULLS.get(), 0, "invalid outputs must not consume input");
    config.allocate[1] = true;
    run(&mut list, &config)?;
    assert_eq!(PULLS.get(), 1);
    Ok(())
}

#[test]
fn output_is_rechecked_after_a_source_queues_automation() -> Status {
    use std::cell::RefCell;
    thread_local! {
        static UNIT: Plugin = setup().0;
        static OUTPUT: RefCell<List> = RefCell::new(buffers());
        static STATUS: Cell<i32> = const { Cell::new(BUSY) };
    }
    extern "C" fn source(
        _: *mut c_void,
        _: *mut Flags,
        _: *const AudioTimeStamp,
        _: u32,
        _: u32,
        _: *mut AudioBufferList,
    ) -> i32 {
        STATUS.set(UNIT.with(|unit| crate::set_parameter(unit, 0, 0, 0, 0.75, 2)));
        OUTPUT.with_borrow_mut(|list| list.buffers[1].mDataByteSize = 0);
        0
    }

    UNIT.with(|unit| {
        // Let the callback reach the caller's output through its own context.
        // The AU may not keep a Rust borrow of the headers across that call.
        let mut right = [0.125_f32; 8];
        let data = OUTPUT.with(|output| {
            let mut list = output.borrow_mut();
            list.buffers[1].mData = right.as_mut_ptr().cast();
            list.buffers[1].mDataByteSize = size_of_val(&right) as u32;
            drop(list);
            NonNull::new(output.as_ptr()).unwrap().cast()
        });
        unit.setup
            .borrow_mut()
            .set_source(Source::Callback(Handler {
                function: source,
                context: null_mut(),
            }));
        unit.initialize()?;
        let mut request = Request {
            time: NonNull::from(&START),
            data,
            frames: 8,
            channels: 2,
        };
        let result = request.run(
            unit,
            &unit.setup.borrow(),
            unit.kernel.borrow_mut().as_mut().unwrap(),
            &mut Flags::empty(),
            Operation::Render(0),
        );
        OUTPUT.with_borrow_mut(|output| *output = buffers());
        assert_eq!(STATUS.get(), 0);
        assert_eq!(result, Err(au::kAudioUnitErr_FormatNotSupported));
        assert_eq!(right, [0.125; 8]);
        Ok(())
    })
}

#[test]
fn a_pending_offset_past_a_short_block_does_not_pull_input() -> Status {
    let (unit, _, config) = setup();
    *unit.setup.borrow_mut() = config;
    unit.initialize()?;
    assert_eq!(crate::set_parameter(&unit, 0, 0, 0, 0.75, 7), 0);
    assert_eq!(
        render_at(&unit, 0.0, 4),
        au::kAudioUnitErr_InvalidParameterValue
    );
    assert_eq!(PULLS.get(), 0);
    assert_eq!(render_at(&unit, 0.0, 8), 0);
    assert_eq!(PULLS.get(), 1);
    assert_eq!(
        f32::from_bits(unit.controls.current().params[0].load(Relaxed)),
        0.5
    );
    Ok(())
}

#[test]
fn rejected_pulls_retire_only_their_own_schedule() -> Status {
    let (unit, _, mut config) = setup();
    config.max_frames = 8;
    *unit.setup.borrow_mut() = config;
    unit.initialize()?;
    unit.controls.queue(0, 1, 0.25)?;
    unit.controls.schedule(std::iter::once((0, 7, 0.75)))?;
    assert_eq!(
        render_at(&unit, 0.0, 9),
        au::kAudioUnitErr_TooManyFramesToProcess
    );
    assert_eq!(PULLS.get(), 0);
    assert_eq!(render_at(&unit, 0.0, 4), 0);
    assert_eq!(
        f32::from_bits(unit.controls.current().params[0].load(Relaxed)),
        0.25
    );
    unit.controls.schedule(std::iter::once((0, 7, 0.75)))?;
    assert_eq!(
        render_bus(&unit, 1, 4.0, 8),
        au::kAudioUnitErr_InvalidElement
    );
    assert_eq!(render_at(&unit, 4.0, 4), 0);
    assert_eq!(
        f32::from_bits(unit.controls.current().params[0].load(Relaxed)),
        0.25
    );
    unit.controls.queue(0, 1, 0.375)?;
    unit.controls.schedule(std::iter::once((0, 7, 0.75)))?;
    let busy = unit.setup.borrow_mut();
    assert_eq!(render_at(&unit, 8., 8), BUSY);
    drop(busy);
    assert_eq!(render_at(&unit, 16., 4), 0);
    assert_eq!(
        f32::from_bits(unit.controls.current().params[0].load(Relaxed)),
        0.375
    );
    unit.controls.schedule(std::iter::once((0, 7, 0.75)))?;
    assert_eq!(
        render_at(&unit, 20., u32::MAX),
        au::kAudioUnitErr_TooManyFramesToProcess
    );
    assert_eq!(render_at(&unit, 20., 4), 0);
    Ok(())
}

#[test]
fn repeated_pull_keeps_private_audio_and_defers_new_automation() -> Status {
    let (unit, mut kernel, setup) = setup();
    let render = |kernel: &mut Kernel, list: &mut List, time: &AudioTimeStamp| {
        Request {
            time: NonNull::from(time),
            data: NonNull::from(list).cast(),
            frames: 8,
            channels: 2,
        }
        .run(
            &unit,
            &setup,
            kernel,
            &mut Flags::empty(),
            Operation::Render(0),
        )
    };
    FAILURE.set(BUSY);
    assert_eq!(render(&mut kernel, &mut buffers(), &START), Err(BUSY));
    let mut first = buffers();
    render(&mut kernel, &mut first, &START)?;
    assert_eq!(PULLS.get(), 2);
    let expected = kernel.output[0].to_vec();
    // The first consumer can overwrite the AU-provided buffer in place.
    assert_eq!(first.buffers[0].mData, kernel.input[0].as_mut_ptr().cast());
    kernel.input[0].fill(0.75);
    unit.controls.queue(0, 3, 0.25)?;

    let mut second = buffers();
    let mut samples = [0.0_f32; 8];
    second.buffers[0].mData = samples.as_mut_ptr().cast();
    assert_eq!(
        render(&mut kernel, &mut second, &START),
        Err(au::kAudioUnitErr_FormatNotSupported)
    );
    second.buffers[0].mDataByteSize = 32;
    render(&mut kernel, &mut second, &START)?;
    assert_eq!(samples.as_slice(), expected);
    assert_eq!(PULLS.get(), 2);
    let gain = || f32::from_bits(unit.controls.current().params[0].load(Relaxed));
    assert_eq!(gain(), 0.5);

    let next = AudioTimeStamp {
        mSampleTime: 8.0,
        ..START
    };
    render(&mut kernel, &mut first, &next)?;
    assert_eq!(PULLS.get(), 3);
    assert_eq!(gain(), 0.25);
    Ok(())
}

#[test]
fn cache_depends_on_time_length_source_and_lifecycle() -> Status {
    let (unit, mut kernel, mut setup) = setup();
    let run = |kernel: &mut Kernel, setup: &Setup, time: &AudioTimeStamp, frames, op| -> Status {
        let mut list = buffers();
        let mut flags = Flags::UnitRenderAction_OutputIsSilence;
        let mut request = Request {
            time: NonNull::from(time),
            data: NonNull::from(&mut list).cast(),
            frames,
            channels: 2,
        };
        request.run(&unit, setup, kernel, &mut flags, op)?;
        assert!(!flags.contains(Flags::UnitRenderAction_OutputIsSilence));
        Ok(())
    };
    let render = Operation::Render(0);
    for frames in [4, 4, 8, 8] {
        run(&mut kernel, &setup, &START, frames, render)?;
    }
    assert_eq!(PULLS.get(), 2);
    run(&mut kernel, &setup, &START, 0, Operation::Process)?;
    run(&mut kernel, &setup, &START, 8, render)?;
    assert_eq!(
        PULLS.get(),
        2,
        "an empty Process discarded the cached render"
    );
    unit.controls.queue(0, 7, 0.25)?;
    assert_eq!(
        run(&mut kernel, &setup, &START, 4, Operation::Process),
        Err(au::kAudioUnitErr_InvalidParameterValue)
    );
    run(&mut kernel, &setup, &START, 8, render)?;
    assert_eq!(
        PULLS.get(),
        2,
        "a rejected Process discarded the cached render"
    );
    kernel.reset();
    run(&mut kernel, &setup, &START, 8, render)?;
    assert_eq!(PULLS.get(), 3);
    setup.set_source(setup.source);
    run(&mut kernel, &setup, &START, 8, render)?;
    assert_eq!(PULLS.get(), 4);
    run(&mut kernel, &setup, &START, 8, Operation::Process)?;
    run(&mut kernel, &setup, &START, 8, render)?;
    assert_eq!(PULLS.get(), 5);
    let mut stamp = AudioTimeStamp {
        mFlags: AudioTimeStampFlags::HostTimeValid,
        ..START
    };
    for host in [0, 0, 12] {
        stamp.mHostTime = host;
        run(&mut kernel, &setup, &stamp, 8, render)?;
    }
    assert_eq!(PULLS.get(), 7);
    stamp.mFlags = AudioTimeStampFlags::NothingValid;
    for _ in 0..2 {
        run(&mut kernel, &setup, &stamp, 8, render)?;
    }
    assert_eq!(PULLS.get(), 9);
    run(&mut kernel, &setup, &START, 8, render)?;
    run(&mut kernel, &setup, &START, 0, render)?;
    let pulls = PULLS.get();
    run(&mut kernel, &setup, &START, 8, render)?;
    assert_eq!(
        PULLS.get(),
        pulls,
        "an empty Render discarded the cached render"
    );
    Ok(())
}

#[test]
fn scheduled_batch_belongs_only_to_the_notified_render() -> Status {
    use crate::schedule;
    thread_local! {
        static UNIT: Plugin = setup().0;
        static EVENTS: Cell<Option<f32>> = const { Cell::new(None) };
        static RESULT: Cell<i32> = const { Cell::new(0) };
    }

    extern "C" fn notify(
        _: *mut c_void,
        flags: *mut Flags,
        _: *const AudioTimeStamp,
        _: u32,
        _: u32,
        _: *mut AudioBufferList,
    ) -> i32 {
        // SAFETY: Request::notify supplies a live flags word for this call.
        if unsafe { *flags }.contains(Flags::UnitRenderAction_PreRender)
            && let Some(value) = EVENTS.take()
        {
            let batch = [schedule::event(0, 0.1), schedule::event(6, value)];
            RESULT.set(UNIT.with(|unit| schedule::submit(unit, &batch)));
        }
        0
    }

    UNIT.with(|unit| {
        let (_, _, mut config) = setup();
        config.notify.push(Handler {
            function: notify,
            context: null_mut(),
        });
        *unit.setup.borrow_mut() = config;
        unit.initialize()?;
        let pull = |sample_time, frames| render_at(unit, sample_time, frames);
        let gain = || f32::from_bits(unit.controls.current().params[0].load(Relaxed));
        EVENTS.set(Some(0.75));
        assert_eq!(pull(0.0, 8), 0);
        assert_eq!(RESULT.get(), 0);
        assert_eq!(gain(), 0.75);
        unit.controls.queue(0, 3, 0.375)?;
        EVENTS.set(Some(0.5));
        assert_eq!(pull(0.0, 8), 0);
        assert_eq!(gain(), 0.75, "a cached pull applied frame zero");
        assert_eq!(pull(8.0, 4), 0, "cached events reached a shorter block");
        assert_eq!(gain(), 0.375, "a direct change was discarded");

        FAILURE.set(BUSY);
        EVENTS.set(Some(0.25));
        assert_eq!(pull(12.0, 8), BUSY);
        assert_eq!(pull(12.0, 4), 0);
        assert_eq!(gain(), 0.375);

        for frames in [0, 4] {
            EVENTS.set(Some(0.5));
            assert_eq!(pull(16.0, frames), 0);
            assert_eq!(RESULT.get(), au::kAudioUnitErr_InvalidParameterValue);
            assert_eq!(gain(), 0.375);
        }
        Ok(())
    })
}

#[test]
fn a_processor_panic_still_pairs_the_pre_and_post_notifications() -> Status {
    use airwindows_dsp::{Descriptor, Metadata, Precision};
    #[derive(Default)]
    struct Broken;
    impl airwindows_dsp::Kernel<0> for Broken {
        fn render(&mut self, _: Precision, _: f64, _: &[f32; 0], _: &mut [f64], _: &mut [f64]) {
            panic!("interrupted render")
        }
    }
    const DESC: Descriptor = Descriptor::stereo::<Broken, _>(Metadata::stereo("Test", &[]));
    thread_local! {
        static UNIT: Plugin=Plugin::new(&DESC,u32::from_be_bytes(*b"tERR"));
        static PAIR: Cell<[i32;2]>=const{Cell::new([-1,-1])};
    }
    extern "C" fn observe(
        _: *mut c_void,
        _: *mut Flags,
        _: *const AudioTimeStamp,
        _: u32,
        _: u32,
        _: *mut AudioBufferList,
    ) -> i32 {
        let error = UNIT.with(|unit| unit.last_error.swap(0, Relaxed));
        PAIR.set([PAIR.get()[1], error]);
        0
    }
    UNIT.with(|unit| {
        let (_, _, mut config) = setup();
        config.notify.push(Handler {
            function: observe,
            context: null_mut(),
        });
        *unit.setup.borrow_mut() = config;
        unit.initialize()?;
        let error = au::kAudioUnitErr_FailedInitialization;
        assert_eq!(render_at(unit, 0., 8), error);
        assert_eq!(PAIR.get(), [0, error]);
        assert_eq!(unit.last_error.load(Relaxed), 0);
        assert_eq!(render_at(unit, 8., 8), error);
        assert_eq!(PULLS.get(), 1);
        Ok(())
    })
}

#[test]
fn a_callback_requires_input_storage_even_when_the_host_provides_the_output() {
    for input in [false, true] {
        for output in [false, true] {
            let (unit, _, mut config) = setup();
            config.allocate = [input, output];
            let mut kernel = Kernel::allocate(unit.desc, 8, 44100., config.allocate);
            assert_eq!(kernel.input[0].len(), if input || output { 8 } else { 0 });
            assert_eq!(kernel.output[1].len(), 8);
            let mut storage = [[0f32; 8]; 2];
            let mut list = buffers();
            for (buf, channel) in list.buffers.iter_mut().zip(&mut storage) {
                buf.mData = channel.as_mut_ptr().cast();
                buf.mDataByteSize = size_of_val(channel) as u32;
            }
            let result = Request {
                time: NonNull::from(&START),
                data: NonNull::from(&mut list).cast(),
                frames: 8,
                channels: 2,
            }
            .run(
                &unit,
                &config,
                &mut kernel,
                &mut Flags::empty(),
                Operation::Render(0),
            );
            assert_eq!(
                result,
                if input {
                    Ok(())
                } else {
                    Err(au::kAudioUnitErr_InvalidPropertyValue)
                }
            );
            assert_eq!(PULLS.get(), u32::from(input));
        }
    }
}

#[test]
fn a_rejected_short_slice_preserves_valid_direct_changes_only() -> Status {
    let (unit, _, config) = setup();
    *unit.setup.borrow_mut() = config;
    unit.initialize()?;
    for (offset, value) in [(1, 0.25), (7, 0.75)] {
        assert_eq!(crate::set_parameter(&unit, 0, 0, 0, value, offset), 0);
    }
    unit.controls
        .schedule([(0, 2, 0.375), (0, 6, 1.)].into_iter())?;
    assert_eq!(
        render_at(&unit, 0., 4),
        au::kAudioUnitErr_InvalidParameterValue
    );
    assert_eq!(PULLS.get(), 0);
    assert_eq!(render_at(&unit, 0., 4), 0);
    assert_eq!(PULLS.get(), 1);
    assert_eq!(
        f32::from_bits(unit.controls.current().params[0].load(Relaxed)),
        0.25
    );
    Ok(())
}
