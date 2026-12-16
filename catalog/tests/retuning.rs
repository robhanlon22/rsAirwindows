//! Filter poles can be stable at either endpoint and unstable when switched.
#![forbid(unsafe_code)]
use airwindows_catalog::CATALOG;

#[test]
fn rapid_retuning_cannot_poison_filter_feedback() {
    // Half-scale input. The slowest runaway in the original filters
    // first returned a nonfinite sample after 2,911 blocks.
    let cases = [
        "Baxandall",
        "BigAmp",
        "Biquad",
        "BiquadDouble",
        "BiquadOneHalf",
        "BiquadPlus",
        "BiquadStereo",
        "BiquadTriple",
        "FireAmp",
        "HipCrush",
        "Isolator",
        "Isolator3",
        "LeadAmp",
        "LilAmp",
        "MidAmp",
        "NonlinearSpace",
        "SlewSonic",
        "X2Buss",
        "XNotch",
        "XRegion",
        "YBandpass",
        "YHighpass",
        "YLowpass",
        "YNotBandpass",
        "YNotHighpass",
        "YNotLowpass",
        "YNotNotch",
        "YNotch",
        "ZRegion",
    ];
    for name in cases {
        let desc = CATALOG
            .iter()
            .find(|d| d.name == name)
            .expect("registered filter");
        for rate in [44_100., 192_000.] {
            for single in [false, true] {
                for first_pair in [false, true] {
                    let mut controls = vec![1.0; desc.params.len()];
                    let mut processor = (desc.create)();
                    let last = controls.len() - 1;
                    let moving = if first_pair { last.min(2) } else { last };
                    for block in 0..3100 {
                        let input = if block >= 3000 {
                            for (x, p) in controls.iter_mut().zip(desc.params) {
                                *x = p.default;
                            }
                            0.0
                        } else {
                            controls[..moving].fill((block % 2) as f32);
                            if block % 2 == 0 { 0.5 } else { -0.5 }
                        };
                        let mut left = [input; 11];
                        let mut right = [input * (-0.75); 11];
                        if single {
                            processor.process_f32(rate, &controls, &mut left, &mut right);
                        } else {
                            processor.process(rate, &controls, &mut left, &mut right);
                        }
                        assert!(
                            left.iter().chain(&right).all(|x| x.abs() < 1024.0),
                            "{name} rate={rate} block={block} single={single} first_pair={first_pair}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn asymmetric_block_lengths_do_not_pump_feedback() {
    // Three frames at minimum, one at maximum is enough to drive an
    // unstable pole even with the other controls left at their defaults.
    for (name, control, low_frames, blocks, limit) in [
        ("Infinity", 0, 3, 2600, 32.0),
        ("Infinity2", 0, 3, 2600, 32.0),
        ("MatrixVerb", 0, 3, 2600, 32.0),
        ("ZRegion2", 1, 3, 2600, 32.0),
        // The longer interval also exercises ringing in the output
        // filter after the cutoff falls from 10 kHz to 100 Hz.
        ("Infinity", 0, 128, 256, 16.0),
        ("Infinity2", 0, 128, 256, 16.0),
    ] {
        let desc = CATALOG
            .iter()
            .find(|d| d.name == name)
            .expect("registered processor");
        for single in [false, true] {
            let mut controls: Vec<_> = desc.params.iter().map(|p| p.default).collect();
            let mut processor = (desc.create)();
            for block in 0..blocks {
                let (value, x, count) = if block % 2 == 0 {
                    (1.0, 0.125, 1)
                } else {
                    (0.0, -0.25, low_frames)
                };
                controls[control] = value;
                let mut left = [x; 128];
                let mut right = [-0.75 * x; 128];
                let l = &mut left[..count];
                let r = &mut right[..count];
                if single {
                    processor.process_f32(44_100.0, &controls, l, r);
                } else {
                    processor.process(44_100.0, &controls, l, r);
                }
                assert!(
                    l.iter().chain(r.iter()).all(|x| x.abs() < limit),
                    "{name} low={low_frames} block={block} single={single} {l:?} {r:?}"
                );
            }
        }
    }
}

#[test]
fn the_first_filter_response_is_independent_of_buffer_size() {
    // Include non-default presets. In particular, Isolator2 would
    // return the dry input with its default controls.
    let y: &[f32] = &[0.18, 0.65, 0.23, 0.16, 0.77, 0.88];
    let z: &[f32] = &[0.12, 0.7, 0.38, 0.8];
    let cases: &[(&str, &[f32])] = &[
        ("Isolator2", &[0.52, 0.1, 0.9, 0.1]),
        ("Isolator3", &[0.5, 0.0]),
        ("YBandpass", y),
        ("YHighpass", y),
        ("YLowpass", y),
        ("YNotch", y),
        ("ZBandpass2", z),
        ("ZHighpass2", z),
        ("ZLowpass2", z),
        ("ZNotch2", z),
        ("ZRegion2", &[0.12, 0.35, 0.7, 0.8, 0.85]),
    ];
    for &(name, controls) in cases {
        let desc = CATALOG
            .iter()
            .find(|d| d.name == name)
            .expect("registered filter");
        for rate in [44_100., 192_000.] {
            for single in [false, true] {
                let mut processor = (desc.create)();
                let mut impulse = |block: usize| {
                    let mut left = [0.; 512];
                    let mut right = [0.; 512];
                    left[0] = 0.125;
                    right[0] = -0.0625;
                    for (l, r) in left.chunks_mut(block).zip(right.chunks_mut(block)) {
                        if single {
                            processor.process_f32(rate, controls, l, r);
                        } else {
                            processor.process(rate, controls, l, r);
                        }
                    }
                    processor.reset();
                    [left, right]
                };
                // A one-frame call reaches the requested response immediately.
                let expected = impulse(1);
                for block in [256, 512] {
                    let result = impulse(block);
                    for (lane, (out, reference)) in result.iter().zip(&expected).enumerate() {
                        // Interpolating identical floating-point endpoints
                        // can still change a coefficient's last bit.
                        let mismatch = out.iter().zip(reference).position(|(x, y)| {
                            let delta = (x - y).abs();
                            !delta.is_finite() || delta > 1e-9
                        });
                        assert_eq!(
                            mismatch, None,
                            "{name} {rate} Hz single={single} lane={lane} block={block}"
                        );
                    }
                }
            }
        }
    }
}
