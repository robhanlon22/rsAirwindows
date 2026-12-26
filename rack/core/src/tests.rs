use super::*;

fn effect(name: &str) -> &'static Descriptor {
    airwindows_processors::find(name)
        .expect("compiled kernel")
        .descriptor()
}

fn wire(routing: Routing, size: usize) -> Processor {
    Processor::new(effect("BitShiftGain"), routing, size, 48_000.).expect("supported size")
}

fn cable(channels: u32, first: f32) -> Port {
    Port {
        channels,
        voltages: std::array::from_fn(|i| first + i as f32 / 8.),
    }
}

fn frame<const CV: usize>() -> Frame<CV> {
    Frame {
        knobs: [0.5; SLOTS],
        ..Frame::default()
    }
}

#[test]
fn abi_supports_both_panel_layouts() {
    assert_eq!(size_of::<Port>(), 68);
    assert_eq!(size_of::<Frame>(), 1148);
    assert_eq!(size_of::<Frame<SLOTS>>(), 3092);
    assert_eq!(SLOTS, airwindows_catalog::MAX_PARAMETERS);
    assert_eq!(std::mem::offset_of!(Frame, outputs), 1012);
    assert_eq!(std::mem::offset_of!(Frame<SLOTS>, outputs), 2956);
    let mut full = frame::<SLOTS>();
    let short = frame::<CABLES>();
    full.cv[36] = cable(1, 2.5);
    full.atten[36] = -0.5;
    assert_eq!(full.value(36, 15), 0.25);
    assert_eq!(short.value(36, 15), 0.5);
    full.knobs[36] = f32::NAN;
    assert_eq!(full.value(36, 0), 0.);
}

#[test]
fn reject_invalid_modes_block_sizes_and_rates() {
    for mode in 0..=5 {
        assert_eq!(Routing::from_id(mode).expect("mode") as u32, mode);
    }
    assert_eq!(Routing::from_id(6), None);
    for (n, rate) in [
        (0, 48_000.),
        (3, 48_000.),
        (128, 48_000.),
        (4, 44_099.9),
        (16, 192_001.),
        (16, f64::NAN),
        (16, f64::INFINITY),
    ] {
        assert!(Processor::new(effect("BitShiftGain"), Routing::Poly, n, rate).is_none());
    }
}

#[test]
fn cables_clip_to_sixteen_channels_and_ignore_missing_or_invalid_samples() {
    let mut p = cable(u32::MAX, 1.);
    p.voltages[3] = f32::NAN;
    assert_eq!(p.get(3), 0.);
    assert_eq!(p.get(15), 2.875);
    assert_eq!(p.get(16), 0.);
    assert_eq!(p.get(usize::MAX), 0.);
    let mut sum = wire(Routing::InterleavedSum, 4);
    let mut f = frame::<0>();
    f.inputs = [cable(3, 0.25), cable(2, 0.125)];
    for _ in 0..4 {
        sum.step(&mut f);
    }
    for (port, expected) in f.outputs.iter().zip([0.875, 0.625]) {
        assert_eq!(port.channels, 1);
        assert!((port.get(0) - expected).abs() < 2e-6);
    }
}

#[test]
fn round_trip_mixmaster_packing_for_every_polyphony() {
    for count in 1..=16 {
        let mut pack = wire(Routing::Pack, 4);
        let mut through = wire(Routing::Interleaved, 4);
        let mut unpack = wire(Routing::Unpack, 4);
        let mut a = frame::<10>();
        let mut b = frame::<37>();
        let mut c = frame::<37>();
        a.inputs = [cable(count, 0.25), cable(count, -4.)];
        for _ in 0..10 {
            pack.step(&mut a);
            b.inputs = a.outputs;
            through.step(&mut b);
            c.inputs = b.outputs;
            unpack.step(&mut c);
        }
        for (input, output) in a.inputs.into_iter().zip(c.outputs) {
            assert_eq!(output.channels, count);
            for i in 0..count as usize {
                assert!((input.get(i) - output.get(i)).abs() < 2e-6);
            }
        }
    }
}

fn compare<const CV: usize>(size: usize, rate: f64) {
    let descriptor = effect("DCVoltage");
    let mut direct = (descriptor.activate)(rate);
    let mut p = Processor::new(descriptor, Routing::Sum, size, rate).expect("supported clock");
    let mut f = frame::<CV>();
    f.inputs[0] = cable(1, 0.);
    f.atten[0] = 1.;
    let mut expected = std::collections::VecDeque::from(vec![0.; size - 1]);
    for (volts, target) in [(0., 0.5), (2.5, 1.), (-4., 0.), (1.25, 0.75), (0., 0.5)] {
        let mut left = vec![0.; size];
        let mut right = vec![0.; size];
        direct.process_f32(rate, &[target], &mut left, &mut right);
        expected.extend(left.iter().map(|x| *x as f32 * 5.));
        for i in 0..size {
            f.cv[0] = cable(1, if i + 1 == size { volts } else { -2.5 });
            p.step(&mut f);
            let sample = expected.pop_front().expect("queued sample");
            for output in f.outputs {
                assert_eq!(output.get(0), sample);
            }
        }
    }
}

#[test]
fn both_panels_latch_the_last_cv_sample_and_add_size_minus_one_frames() {
    for rate in [44_100., 47_952.048, 96_000., 192_000.] {
        for size in [4, 8, 16, 32, 64] {
            compare::<CABLES>(size, rate);
            compare::<SLOTS>(size, rate);
        }
    }
}

#[test]
fn cv_follows_the_voice_or_broadcasts_a_mono_cable() {
    for channels in [1, 3] {
        let mut p =
            Processor::new(effect("DCVoltage"), Routing::Poly, 4, 44_100.).expect("processor");
        let mut f = frame::<37>();
        f.inputs[0] = cable(3, 0.25);
        f.cv[0] = cable(channels, 0.5);
        f.atten[0] = -0.5;
        for _ in 0..16 {
            p.step(&mut f);
        }
        for i in 0..3 {
            let offset = f.cv[0].get(if channels == 1 { 0 } else { i });
            for output in f.outputs {
                assert!((output.get(i) - (f.inputs[0].get(i) - offset)).abs() < 2e-5);
            }
        }
    }
}

#[test]
fn engine_swaps_complete_banks_without_allocating_or_freeing_on_the_audio_thread() {
    let engine = Engine::default();
    let mut f = frame::<SLOTS>();
    for mode in 0..=5 {
        engine.set(Some(wire(Routing::Sum, 64)));
        engine.set(Some(wire(Routing::from_id(mode).expect("mode"), 4)));
        let alloc = allocation_counter::measure(|| {
            for count in [1, 16, 2, 11, 12, 3, 16, 16] {
                f.inputs[0] = cable(count, 1.);
                engine.step(&mut f);
            }
        });
        assert_eq!((alloc.count_total, alloc.count_current), (0, 0));
        assert_ne!(f.outputs[0].get(0), 0.);
        engine.set(None);
        let alloc = allocation_counter::measure(|| engine.step(&mut f));
        assert_eq!((alloc.count_total, alloc.count_current), (0, 0));
        assert_eq!(f.outputs[0].get(0), 0.);
    }
}

#[test]
fn shrinking_polyphony_clears_partial_audio_in_retired_channels() {
    let mut p = wire(Routing::Poly, 4);
    let mut f = frame::<CABLES>();
    f.inputs[0] = cable(2, 1.);
    p.step(&mut f);
    p.step(&mut f);
    f.inputs[0].channels = 1;
    p.step(&mut f);
    assert_eq!(f.outputs[1].channels, 1);
    f.inputs[0] = cable(2, 2.);
    for _ in 0..3 {
        p.step(&mut f);
        for output in f.outputs {
            assert!((output.get(0) - 1.).abs() < 2e-6);
            assert!(output.get(1).abs() < 2e-6);
        }
    }
    p.step(&mut f);
    assert!((f.outputs[0].get(1) - 2.125).abs() < 2e-6);
}

#[test]
fn left_only_input_is_mirrored_after_both_gain_stages() {
    let mut p = wire(Routing::Sum, 8);
    let mut f = frame::<SLOTS>();
    f.inputs[0] = cable(2, 1.);
    f.input_gain = 0.5;
    f.output_gain = 0.25;
    for _ in 0..8 {
        p.step(&mut f);
    }
    for output in f.outputs {
        assert!((output.get(0) - 2.125 / 8.).abs() < 2e-6);
    }
}
