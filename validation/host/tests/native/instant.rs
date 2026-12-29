//! Deliberately discrete automation. Submit one event at a time in both
//! native precisions, including changes shorter than a smoothing ramp.
use super::{Vst3, find, load_small};

#[test]
fn a_slew_hold_captures_the_previous_voltage_and_releases_for_one_frame() {
    for name in ["Slew", "GoldenSlew"] {
        let d = find(name);
        let mut fx = load_small(d);
        for rate in [44_100., 48_000., 88_200., 96_000., 192_000.] {
            let lag = d.latency_at(rate) as usize;
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let (mut l, mut r) = ([0.125; 800], [-0.0625; 800]);
                l[136..650].fill(0.25);
                r[136..650].fill(-0.1875);
                for (start, end, limit) in
                    [(0, 128, 0.), (128, 641, 1.), (641, 642, 0.), (642, 800, 1.)]
                {
                    process(
                        &mut fx,
                        rate,
                        &[limit],
                        &mut l[start..end],
                        &mut r[start..end],
                    );
                }
                for (signal, first, next) in [(&l, 0.125, 0.25), (&r, -0.0625, -0.1875)] {
                    for (i, x) in signal.iter().enumerate().skip(128 + lag) {
                        let expected = if i < 641 + lag { first } else { next };
                        assert!((x - expected).abs() < 1e-7, "{name} {rate} frame {i}: {x}");
                    }
                }
            }
        }
    }
}

#[test]
fn bit_pan_never_inserts_an_intermediate_gain() {
    for name in ["BitShiftPan", "BitDualPan"] {
        let mut fx = load_small(find(name));
        for process in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            let mut check = |controls: &[f32], expected| {
                let (mut l, mut r) = ([0.125], [-0.25]);
                process(&mut fx, 48_000., controls, &mut l, &mut r);
                assert_eq!([l[0], r[0]], expected, "{name} {controls:?}");
            };
            if name == "BitShiftPan" {
                check(&[0.5, 0.625], [0.125, -0.25]);
                check(&[0.5, 0.625_f32.next_up()], [0.0625, -0.25]);
                check(&[1., 0.25], [0.5, -0.25]);
                check(&[0., 1.], [0.; 2]);
            } else {
                check(&[0.5, 0., 0.5, 1.], [0.125, -0.25]);
                check(&[0.5, 1., 0.5, 0.], [-0.25, 0.125]);
                check(&[1., 0.25, 0.5, 0.75], [0.4375, -0.125]);
                check(&[0., 1., 0., 0.], [0.; 2]);
            }
        }
    }
}

#[test]
fn only_the_original_filters_switch_to_dry_for_a_one_frame_edit() {
    for (stepped, smooth) in [
        ("YNotLowpass", "YLowpass"),
        ("YNotHighpass", "YHighpass"),
        ("YNotBandpass", "YBandpass"),
        ("YNotNotch", "YNotch"),
        ("ZLowpass", "ZLowpass2"),
        ("ZHighpass", "ZHighpass2"),
        ("ZBandpass", "ZBandpass2"),
        ("ZNotch", "ZNotch2"),
        ("ZRegion", "ZRegion2"),
    ] {
        for name in [stepped, smooth] {
            let d = find(name);
            let mut fx = load_small(d);
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let mut controls: Vec<_> = d.params.iter().map(|p| p.default).collect();
                let (mut l, mut r) = ([0.125; 129], [-0.25; 129]);
                l[128] = -0.4375;
                r[128] = 0.375;
                process(&mut fx, 44_100., &controls, &mut l[..128], &mut r[..128]);
                *controls.last_mut().unwrap() = 0.;
                process(&mut fx, 44_100., &controls, &mut l[128..], &mut r[128..]);
                let delta = (l[128] + 0.4375).abs().max((r[128] - 0.375).abs());
                if name == stepped {
                    assert!(delta < 1e-7, "{name}: {delta}");
                } else {
                    assert!(delta > 0.001, "{name}: {delta}");
                }
            }
        }
    }
}

#[test]
fn a_one_frame_mix_edit_between_filter_ticks_keeps_the_wet_history_live() {
    for name in [
        "YNotLowpass",
        "YNotHighpass",
        "YNotBandpass",
        "YNotNotch",
        "ZLowpass",
        "ZHighpass",
        "ZBandpass",
        "ZNotch",
        "ZRegion",
    ] {
        let d = find(name);
        let mut fx = load_small(d);
        // Z's first stage spans the lower half of Filter Depth.
        // 0.25 selects a quarter wet on both the squared and linear controls.
        let full = if d.params.len() == 4 { 0.5 } else { 1. };
        let input = std::array::from_fn::<_, 768, _>(|i| {
            f64::from((0.125 * (0.125 * i as f64 + 0.237).cos()) as f32)
        });
        for rate in [48_000., 88_200., 96_000., 176_400., 192_000.] {
            let lag = d.latency_at(rate) as usize;
            for process in [Vst3::process, Vst3::process_f32] {
                let [wet, edited] = [false, true].map(|edit| {
                    fx.reset();
                    let mut p: Vec<_> = d.params.iter().map(|p| p.default).collect();
                    let [mut l, mut r] = [input, input.map(|x| -x)];
                    for (start, end, value) in [
                        (0, 400, full),
                        (400, 401, 0.),
                        (401, 402, 0.25),
                        (402, 403, full),
                        (403, 404, 0.),
                        (404, 512, 0.),
                        (512, 768, full),
                    ] {
                        *p.last_mut().unwrap() = if edit { value } else { full };
                        process(&mut fx, rate, &p, &mut l[start..end], &mut r[start..end]);
                    }
                    [l, r]
                });
                for ch in 0..2 {
                    assert!(wet[ch].iter().any(|x| x.abs() > 0.001));
                    for (i, &x) in input.iter().take(input.len() - lag).enumerate() {
                        let dry = if ch == 0 { x } else { -x };
                        let filtered = wet[ch][i + lag];
                        let expected = match i {
                            400 | 403..=511 => dry,
                            401 => dry * 0.75 + filtered * 0.25,
                            _ => filtered,
                        };
                        let error = (edited[ch][i + lag] - expected).abs();
                        assert!(
                            error < 1e-7,
                            "{name} {rate} ch {ch} frame {i} error {error}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_initial_wet_setting_preserves_the_entire_conversion_window() {
    for (name, balance) in [("YNotHighpass", 0.75), ("ZNotch", 0.5), ("ZRegion", 1.)] {
        let d = find(name);
        let mut fx = load_small(d);
        let mut p: Vec<_> = d.params.iter().map(|p| p.default).collect();
        *p.last_mut().unwrap() = balance;
        // An integral number of design ticks aligns both responses.
        // Include the leading edge before the reported group delay.
        for rate in [88_200., 176_400.] {
            let [cold, primed] = [0, 256].map(|padding| {
                fx.reset();
                let mut l = [0.; 768];
                let mut r = l;
                l[padding] = 0.125;
                r[padding] = -0.25;
                fx.process(rate, &p, &mut l, &mut r);
                [l, r]
            });
            for ch in 0..2 {
                for i in 0..512 {
                    let delta = cold[ch][i] - primed[ch][i + 256];
                    assert!(delta.abs() < 1e-9, "{name} {rate} frame {i}: {delta}");
                }
            }
        }
    }
}

#[test]
fn isolator_gains_can_gate_single_samples_without_filter_latency() {
    let mut fx = load_small(find("Isolator"));
    for process in [Vst3::process, Vst3::process_f32] {
        for rate in [44_100., 48_000., 88_200., 192_000.] {
            fx.reset();
            for gain in [1., 0., 0.5, 0., 0.25, 1.] {
                let (mut l, mut r) = ([0.125], [-0.25]);
                process(&mut fx, rate, &[0.65, gain, gain], &mut l, &mut r);
                assert_eq!(fx.latency(), 0);
                for (x, input) in [(l[0], 0.125), (r[0], -0.25)] {
                    assert!(
                        (x - input * f64::from(gain)).abs() < 1e-7,
                        "{rate} {gain}: {x}"
                    );
                }
            }
        }
    }
}

#[test]
fn isolator_keeps_filtering_during_full_open_bypass() {
    let mut fx = load_small(find("Isolator"));
    for process in [Vst3::process, Vst3::process_f32] {
        for rate in [44_100., 96_000., 192_000.] {
            let [opened, held] = [1., 0.5].map(|low| {
                fx.reset();
                let (mut l, mut r) = ([0.25; 73], [-0.375; 73]);
                process(&mut fx, rate, &[1., 0., low], &mut l, &mut r);
                if low == 1. {
                    assert!(l.iter().all(|x| (*x - 0.25).abs() < 1e-7));
                    assert!(r.iter().all(|x| (*x + 0.375).abs() < 1e-7));
                }
                let (mut l, mut r) = ([-0.25; 11], [0.375; 11]);
                process(&mut fx, rate, &[1., 0., 0.5], &mut l, &mut r);
                [l, r]
            });
            assert_eq!(opened, held, "{rate} Hz");
        }
    }
}

#[test]
fn isolator_opens_farther_on_a_faster_host() {
    let mut fx = load_small(find("Isolator"));
    for process in [Vst3::process, Vst3::process_f32] {
        // Small-signal gain at 16 kHz through three low-pass sections
        // with normalized cutoff .4999 * .75^(2 * sqrt(rate / 44100)).
        for (rate, db) in [
            (44_100, -31.407),
            (48_000, -22.350),
            (88_200, -2.304),
            (96_000, -2.010),
            (176_400, -1.121),
            (192_000, -1.060),
        ] {
            fx.reset();
            let len = rate / 100;
            let mut l: Vec<_> = (0..2 * len)
                .map(|i| {
                    let phase = std::f64::consts::TAU * 16_000. * i as f64 / rate as f64;
                    0.01 * (phase + 0.24).sin()
                })
                .collect();
            let mut r = l.clone();
            for (a, b) in l.chunks_mut(127).zip(r.chunks_mut(127)) {
                process(&mut fx, rate as f64, &[0.75, 0., 1.], a, b);
            }
            let energy = l[len..].iter().map(|x| x * x).sum::<f64>();
            let gain = 10. * (energy / (len as f64 * 0.00005)).log10();
            assert!((gain - db).abs() < 0.01, "{rate}: {gain} dB");
        }
    }
}

#[test]
fn purest_echo_changes_all_four_read_positions_on_the_edit() {
    let mut fx = load_small(find("PurestEcho"));
    for process in [Vst3::process, Vst3::process_f32] {
        for rate in [44_100., 48_000., 88_200., 192_000.] {
            fx.reset();
            let (mut l, mut r) = ([0.25; 1024], [-0.125; 1024]);
            process(&mut fx, rate, &[0.06, 1., 1., 1., 1.], &mut l, &mut r);
            for (time, expected) in [(0., -0.25), (0.06, 0.15), (0., -0.25)] {
                let (mut l, mut r) = ([-0.25], [0.125]);
                process(&mut fx, rate, &[time, 1., 1., 1., 1.], &mut l, &mut r);
                assert!((l[0] - expected).abs() < 1e-7, "{rate} {time}: {}", l[0]);
                assert!((r[0] + expected * 0.5).abs() < 1e-7);
            }
        }
    }
}
