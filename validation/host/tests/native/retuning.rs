//! Filter poles can be stable at either endpoint and unstable when switched.
use super::load;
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
                    let mut processor = load(desc);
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
            let mut processor = load(desc);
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
                let mut processor = load(desc);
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

#[test]
fn preponderant_can_retune_into_silence_without_amplifying_the_tail() {
    let mut processor = load(super::find("Preponderant"));
    // Excite the selected band in quadrature, then change its center,
    // resonance, or both while the original note is still ringing.
    for (rate, band, from, to, q, next_q) in [
        (44100., 0, 0.75_f32, 0., 1., 1.),
        (44100., 1, 0.5001, 0., 0.5, 0.5),
        (192000., 2, 0.25, 0.25, 0., 1.),
        (44100., 0, 1., 0., 0., 1.),
    ] {
        let exponent = 3.0 * (rate / 44100_f64).cbrt();
        let frequency = (f64::from(from).powf(exponent) * 0.42).max(0.0001);
        for render in [super::Vst3::process, super::Vst3::process_f32] {
            processor.reset();
            let mut controls = [0.25, 0.5, 0.75, q, 1.];
            controls[band] = from;
            let mut left = [0.; 2048];
            let mut right = left;
            for (i, (l, r)) in left.iter_mut().zip(&mut right).enumerate() {
                let phase = std::f64::consts::TAU * frequency * i as f64;
                *l = phase.sin() * 0.125;
                *r = phase.cos() * 0.125;
            }
            render(&mut processor, rate, &controls, &mut left, &mut right);
            controls[band] = to;
            controls[3] = next_q;
            let mut peak = 0.0_f64;
            for _ in 0..4 {
                left.fill(0.);
                right.fill(0.);
                render(&mut processor, rate, &controls, &mut left, &mut right);
                for sample in left.iter().chain(&right) {
                    assert!(sample.abs() < 0.8, "{rate} Hz band {band}: {sample}");
                    peak = peak.max(sample.abs());
                }
            }
            assert!(peak > 0.01, "lost the tail of band {band} at {rate} Hz");
        }
    }
}

#[test]
fn switching_filter_response_retains_a_quiet_tail_in_both_lanes() {
    // Start at Q = 0.2 and a quarter of the sample rate. Moving from
    // low-pass to notch near DC used to clip almost the entire tail.
    let mut l = [0.; 1024];
    let mut r = l;
    for name in [
        "Biquad",
        "BiquadDouble",
        "BiquadTriple",
        "BiquadOneHalf",
        "BiquadStereo",
    ] {
        let mut p = super::load_small(super::find(name));
        let control = |value: f64| {
            if name == "BiquadStereo" {
                value as f32
            } else {
                value.cbrt() as f32
            }
        };
        let before = [0., control(0.5), control(0.19 / 29.99), 1.];
        let after = [1., 0., control(0.697 / 29.99), 1.];
        for process in [super::Vst3::process, super::Vst3::process_f32] {
            p.reset();
            for (i, (x, y)) in l.iter_mut().zip(&mut r).enumerate() {
                let angle = i as f64 * std::f64::consts::TAU * 0.03;
                *x = angle.cos() * 0.125;
                *y = angle.sin() * 0.125;
            }
            process(&mut p, 44100., &before, &mut l, &mut r);
            for _ in 0..3 {
                l.fill(0.);
                r.fill(0.);
                process(&mut p, 44100., &after, &mut l, &mut r);
                for samples in [&l, &r] {
                    assert!(samples.iter().all(|s| s.abs() < 0.3), "{name} burst");
                    assert!(
                        samples.iter().any(|s| s.abs() > 1e-5),
                        "{name} cleared the filter"
                    );
                }
            }
        }
    }
}

#[test]
fn a_resonance_boost_does_not_reprocess_a_note_through_three_peaks() {
    let mut p = super::load_small(super::find("BiquadTriple"));
    let cutoff = 0.02_f32.cbrt();
    let mut controls = [1. / 3., cutoff, (0.697_f32 / 29.99).cbrt(), 1.];
    let mut l = [0.; 1024];
    let mut r = l;
    for i in 0..l.len() {
        let angle = i as f64 * std::f64::consts::TAU * (0.02 * 0.9999 + 0.0001) * 0.499;
        l[i] = angle.sin() * 0.125;
        r[i] = angle.cos() * 0.125;
    }
    p.process(44100., &controls, &mut l, &mut r);
    controls[2] = 1.;
    for _ in 0..3 {
        l.fill(0.);
        r.fill(0.);
        p.process(44100., &controls, &mut l, &mut r);
        assert!(l.iter().chain(&r).all(|x| x.abs() < 0.1));
    }
}

#[test]
fn closing_holt_keeps_the_impulse_tail_proportional() {
    // At full resonance a single impulse used to reach the output
    // ceiling almost 1,900 samples after moving the cutoff.
    for name in ["Holt", "Holt2"] {
        let mut p = super::load_small(super::find(name));
        for render in [super::Vst3::process, super::Vst3::process_f32] {
            for amplitude in [0.00125, 0.125] {
                p.reset();
                let mut l = [0.; 1024];
                let mut r = l;
                l[1023] = amplitude;
                r[1023] = -amplitude;
                render(&mut p, 44100., &[1.; 5], &mut l, &mut r);
                let mut peaks = [0.0_f64; 2];
                for _ in 0..8 {
                    l.fill(0.);
                    r.fill(0.);
                    render(&mut p, 44100., &[0.1, 1., 1., 1., 1.], &mut l, &mut r);
                    for (peak, lane) in peaks.iter_mut().zip([&l, &r]) {
                        for sample in lane {
                            assert!(
                                sample.abs() < amplitude * 1.5,
                                "{name} {amplitude} {sample}"
                            );
                            *peak = peak.max(sample.abs());
                        }
                    }
                }
                assert!(
                    peaks.iter().all(|&v| v > amplitude * 0.5),
                    "{name} lost a tail"
                );
            }
        }
    }
}

#[test]
fn repeated_holt_forecasts_cannot_pump_a_silent_channel() {
    for (name, high, low) in [
        ("Holt", [0.65, 1., 0.5, 1., 1.], [0.12, 1., 1., 1., 1.]),
        ("Holt2", [1.; 5], [0., 1., 1., 1., 1.]),
    ] {
        let mut p = super::load_small(super::find(name));
        for render in [super::Vst3::process, super::Vst3::process_f32] {
            p.reset();
            for i in 0..1500 {
                let input = if i < 750 { 0.00125 } else { 0. };
                for (len, params, level) in [(1, high, input), (67, low, -2. * input)] {
                    let mut l = [level; 67];
                    let mut r = [0.; 67];
                    render(&mut p, 192000., &params, &mut l[..len], &mut r[..len]);
                    assert!(l[..len].iter().all(|v| v.abs() < 0.01), "{name} cycle {i}");
                    assert!(
                        r[..len].iter().all(|v| v.abs() < 1e-6),
                        "{name} idle cycle {i}"
                    );
                }
            }
        }
    }
}
