//! Endpoint edits measured against an otherwise untouched, driven signal.
use super::edits::{pulse, pulse_at};

#[test]
fn a_one_frame_control_excursion_cannot_switch_the_response_at_once() {
    for (name, index, from, split) in [
        ("Air", 1, 0., false),
        ("Energy", 6, 0., false),
        ("Highpass", 0, 0., false),
        ("Highpass2", 3, 0., true),
        ("Holt", 3, 0., true),
        ("Holt2", 0, 0., false),
        ("Kalman", 1, 0., false),
        ("Lowpass", 0, 0., false),
        ("Lowpass2", 3, 0., true),
        ("MidBump", 3, 1., true),
        ("Preponderant", 3, 0., true),
        ("SideDull", 0, 0., false),
        ("Sidepass", 0, 0., false),
        ("SmoothEQ", 3, 1., true),
        ("SmoothEQ2", 7, 1., true),
        ("Stonefire", 3, 0., true),
        ("Weight", 1, 1., true),
    ] {
        for rate in [44_100., 48_000., 96_000.] {
            let [onset, delayed, peak] = pulse(name, index, rate, from, split);
            assert!(
                onset.max(delayed) < 0.005 && peak < 0.06,
                "{name} at {rate} Hz: {onset}, {delayed}, {peak}"
            );
        }
    }
}

#[test]
fn hot_boosts_retrace_the_first_reversal() {
    for (name, index) in [
        ("DubPlate2", 0),
        ("SmoothEQ", 0),
        ("SmoothEQ2", 2),
        ("Stonefire", 0),
    ] {
        for rate in [44_100., 48_000., 96_000.] {
            for from in [0., 1.] {
                let [_, _, peak] = pulse(name, index, rate, from, true);
                assert!(peak < 0.025, "{name} at {rate} Hz, from {from}: {peak}");
            }
        }
    }
}

#[test]
fn menu_reversals_keep_the_preceding_response_live() {
    for name in [
        "Biquad",
        "BiquadDouble",
        "BiquadTriple",
        "BiquadOneHalf",
        "BiquadStereo",
        "Biquad2",
        "BiquadNonLin",
        "Channel9",
        "HypersonX",
        "UltrasonX",
    ] {
        for rate in [44_100., 48_000., 96_000., 192_000.] {
            for from in [0., 1.] {
                let [start, delayed, peak] = pulse(name, 0, rate, from, true);
                assert!(
                    start.max(delayed) < 0.01 && peak < 0.02,
                    "{name} at {rate} Hz: {start}, {delayed}, {peak}"
                );
            }
        }
    }
}

#[test]
fn changing_the_response_does_not_excite_a_resonant_cascade() {
    use super::{Vst3, find, load};
    for name in ["BiquadDouble", "BiquadTriple"] {
        let d = find(name);
        let mut p = load(d);
        let mut values: Vec<_> = d.params.iter().map(|v| v.default).collect();
        for render in [Vst3::process, Vst3::process_f32] {
            for rate in [44_100., 48_000., 96_000., 192_000.] {
                for reverse in [false, true] {
                    p.reset();
                    let mut block = |start: usize, index: usize| {
                        values[0] = d.menu_value(0, index).unwrap() as f32;
                        let (mut l, mut r): (Vec<_>, Vec<_>) = (start..start + 1024)
                            .map(|i| {
                                let w = std::f64::consts::TAU * (i as f64 - 2048.) / rate;
                                (0.25 * (67. * w).sin(), -0.25 * (53. * w).cos())
                            })
                            .unzip();
                        render(&mut p, rate, &values, &mut l, &mut r);
                        l.into_iter().chain(r).map(f64::abs).fold(0_f64, f64::max)
                    };
                    block(0, usize::from(reverse));
                    block(1024, usize::from(reverse));
                    let peak = block(2048, usize::from(!reverse));
                    assert!(peak < 0.3, "{name} at {rate} Hz, reverse={reverse}: {peak}");
                }
            }
        }
    }
}

#[test]
fn brief_band_edits_cannot_unmute_an_overdriven_stack() {
    for (name, index, from, split) in [
        ("PointyDeluxe", 9, 0., true),
        ("PointyDeluxe", 8, 1., true),
        ("PunchyDeluxe", 6, 1., false),
        ("PointyDeluxe2", 6, 0., true),
        ("ChimeyGuitar", 0, 0., false),
        ("ChimeyGuitar2", 0, 0., false),
        ("ChimeyGuitar2", 8, 0., false),
        ("PunchyGuitar", 9, 0., true),
        ("PointyGuitar", 9, 0., true),
        ("AngleEQ", 7, 0., true),
        ("Zoom", 0, 0., true),
        ("Zoom", 0, 1., true),
    ] {
        for rate in [44_100., 48_000., 96_000.] {
            // Keep the original edit on the same sample of the driven
            // input. Only the observation of the response moves with PDC.
            let mut warm = (rate * 0.019) as usize;
            if name != "Zoom" {
                warm += airwindows_dsp::resample::full_window_latency(rate) as usize;
            }
            if name == "PointyDeluxe" {
                warm += (rate / 44100.).ceil() as usize;
            }
            let [onset, delayed, peak] = pulse_at(name, index, rate, from, split, Some(warm));
            assert!(
                onset.max(delayed) < 0.007 && peak < 0.022,
                "{name} {index} at {rate} Hz: {onset}, {delayed}, {peak}"
            );
        }
    }
}

#[test]
fn driven_band_edits_keep_their_phase_dependent_response() {
    // Keep the two neighboring phases with the largest response in
    // the nine-frame sweep around the original 966-frame fixture.
    // These are the held-versus-edited differences from 0.3.0.
    for (frame, aligned, maximum) in [
        (965, 0.001849413, 0.028595377),
        (969, 0.017529547, 0.050999733),
    ] {
        let [start, delayed, peak] = pulse_at("PointyDeluxe2", 6, 48000., 0., true, Some(frame));
        assert_eq!(start, 0.);
        assert!((delayed - aligned).abs() < 1e-6, "frame {frame}, {delayed}");
        assert!((peak - maximum).abs() < 1e-6, "frame {frame}, {peak}");
    }
}

#[test]
fn one_frame_filter_and_detector_edits_follow_the_audible_path() {
    for (name, index, from, split) in [
        ("Cabs", 3, 0., true),
        ("Capacitor", 1, 0., false),
        ("CStrip", 7, 0., false),
        ("CStrip", 8, 1., true),
        ("CStrip", 11, 1., true),
        ("CStrip2", 6, 0., false),
        ("CStrip2", 7, 1., true),
        ("EQ", 3, 0., true),
        ("Energy2", 6, 0., false),
        ("ToneSlant", 1, 0., false),
        ("YBandpass", 3, 0., false),
        ("YHighpass", 1, 0., false),
        ("YLowpass", 3, 0., false),
        ("YNotch", 2, 1., true),
    ] {
        for rate in [44_100., 48_000., 96_000.] {
            let [onset, delayed, peak] = pulse(name, index, rate, from, split);
            let limit = match name {
                "CStrip" | "EQ" => 0.008,
                "ToneSlant" | "Energy2" | "Capacitor" => 0.0006,
                _ => 0.005,
            };
            assert!(
                onset.max(delayed) < limit && peak < 0.04,
                "{name} {index} at {rate} Hz: {onset}, {delayed}, {peak}"
            );
        }
    }
}

#[test]
fn strip_cutoff_limits_and_cabinet_windows_join_their_neighbours() {
    use super::adjacent::neighbor_response;
    for split in [false, true] {
        for name in ["EQ", "CStrip"] {
            // The old bypass decisions were at 30.01 Hz and 15.99 kHz.
            let high = (0.01f32 / 1570.).sqrt();
            let low = (14.99f32 / 15.).sqrt();
            neighbor_response(name, 6, high, high.next_up(), split);
            neighbor_response(name, 3, low, low.next_down(), split);
            neighbor_response(name, 3, 1., 1f32.next_down(), split);
        }
        neighbor_response("CStrip", 10, 0., f32::MIN_POSITIVE, split);
        neighbor_response("CStrip2", 5, 1., 1f32.next_down(), split);
        for i in 1..=5 {
            let edge = i as f32 / 5.;
            neighbor_response("Cabs", 3, edge, edge.next_down(), split);
        }
    }
}

/// Equal band gains cancel the residuals without clearing the hidden poles.
/// Tilting the EQ later used to expose a full-scale transient in silence.
#[test]
fn deluxe_tilt_cannot_revive_a_silent_channel() {
    use super::{find, load};
    use airwindows_host::{MAX_FRAMES, Vst3};

    for name in ["PointyDeluxe2", "PunchyDeluxe2"] {
        let mut fx = load(find(name));
        for rate in [44_100., 48_000., 96_000., 192_000.] {
            for process in [Vst3::process, Vst3::process_f32] {
                for (side, gap) in [(0, 0.22), (1, 0.1)] {
                    fx.reset();
                    let burst = (rate * 1024. / 44_100.) as usize;
                    let warm = burst + (rate * gap) as usize;
                    let mut lanes = [vec![0.125; warm + burst], vec![0.125; warm + burst]];
                    lanes[side][..burst].fill(0.25);
                    lanes[side][burst..].fill(0.);
                    let [left, right] = &mut lanes;
                    let mut tilt = [1.; 10];
                    tilt[0] = 0.;
                    for (p, span) in [([0.5; 10], 0..warm), (tilt, warm..warm + burst)] {
                        for (l, r) in left[span.clone()]
                            .chunks_mut(MAX_FRAMES)
                            .zip(right[span].chunks_mut(MAX_FRAMES))
                        {
                            process(&mut fx, rate, &p, l, r);
                        }
                    }
                    assert!(lanes[1 - side][warm..].iter().any(|v| v.abs() > 0.01));
                    for sample in &lanes[side][warm - 128..] {
                        assert!(
                            sample.abs() < 1e-6,
                            "{name} at {rate} Hz, lane {side}: {sample}"
                        );
                    }
                }
            }
        }
    }
}

/// A coincident zero crossing must not splice a new frequency or Q
/// directly into the stored history. Measure through converter latency.
#[test]
fn a_one_frame_filter_edit_at_note_off_keeps_the_tail() {
    use super::{find, load};
    use airwindows_host::{MAX_FRAMES, Vst3};
    use std::f64::consts::TAU;
    for name in [
        "Biquad",
        "BiquadDouble",
        "BiquadTriple",
        "BiquadStereo",
        "BiquadOneHalf",
    ] {
        let d = find(name);
        let mut fx = load(d);
        let p: Vec<_> = d.params.iter().map(|v| v.default).collect();
        for process in [Vst3::process, Vst3::process_f32] {
            for rate in [44_100., 48_000., 96_000., 192_000.] {
                let lag = d.latency_at(rate) as usize;
                let warm = 2 * lag + (rate * 0.019) as usize;
                let mut render = |slot: usize, value: f32| {
                    fx.reset();
                    let (mut l, mut r): (Vec<_>, Vec<_>) = (0..warm)
                        .map(|j| {
                            let w = TAU * (j as f64 - warm as f64) / rate;
                            (
                                0.22 * (137. * w).sin()
                                    + 0.18 * (1597. * w).cos()
                                    + 0.13 * (4171. * w).cos(),
                                -0.28 * (619. * w).cos() + 0.11 * (10347. * w).sin(),
                            )
                        })
                        .unzip();
                    for (x, y) in l.chunks_mut(MAX_FRAMES).zip(r.chunks_mut(MAX_FRAMES)) {
                        process(&mut fx, rate, &p, x, y);
                    }
                    let mut edit = p.clone();
                    edit[slot] = value;
                    let mut x = vec![0.; lag + 1024];
                    let mut y = x.clone();
                    process(&mut fx, rate, &edit, &mut x[..1], &mut y[..1]);
                    for (a, b) in x[1..].chunks_mut(31).zip(y[1..].chunks_mut(31)) {
                        process(&mut fx, rate, &p, a, b);
                    }
                    x.extend(y);
                    x
                };
                let held = render(1, p[1]);
                for slot in [1, 2] {
                    for to in [0., 1.] {
                        for (i, (x, y)) in held.iter().zip(render(slot, to)).enumerate() {
                            assert!(
                                (x - y).abs() < 0.004,
                                "{name} at {rate} Hz, slot {slot} to {to}, sample {i}: {x} vs {y}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn hull_means_meet_at_their_limits() {
    use super::adjacent::neighbor_at;
    for rate in [44_100., 96_000., 192_000.] {
        for count in [1., 2., 4., 9., 250., 2000.] {
            let edge = (count / 2000_f64).cbrt() as f32;
            neighbor_at("Hull", 0, edge, edge.next_down(), true, rate);
            if edge < 1. {
                neighbor_at("Hull", 0, edge, edge.next_up(), true, rate);
            }
        }
    }
}

#[test]
fn open_crossovers_meet_at_their_limits() {
    use super::adjacent::neighbor_at;
    for rate in [44_100., 96_000., 192_000.] {
        for name in ["Isolator", "Isolator2"] {
            let low = if name == "Isolator" { 2 } else { 3 };
            for idx in 0..=low {
                let (a, b) = if idx == 0 || idx == low {
                    (1., 1f32.next_down())
                } else {
                    (0., f32::MIN_POSITIVE)
                };
                neighbor_at(name, idx, a, b, false, rate);
            }
        }
    }
}

#[test]
fn moving_mid_peak_taps_do_not_switch_at_quarter_pi() {
    use super::adjacent::neighbor_at;
    for (name, sweep, base) in [
        ("ResEQ2", 0, 0.15),
        ("ConsoleMCChannel", 1, 0.16),
        ("ConsoleMDChannel", 1, 0.16),
    ] {
        for rate in [44_100., 96_000., 192_000.] {
            for tap in [1., 2., 8.] {
                let edge = ((std::f64::consts::FRAC_PI_4 / tap).cbrt() - base) as f32;
                neighbor_at(name, sweep, edge, edge.next_down(), true, rate);
                neighbor_at(name, sweep, edge, edge.next_up(), true, rate);
            }
            neighbor_at(name, sweep + 1, 1., 1f32.next_down(), true, rate);
        }
    }
}

#[test]
fn neighboring_sparse_windows_and_centers_share_the_same_limit() {
    use super::adjacent::neighbor_at;
    for rate in [44_100., 48_000., 192_000.] {
        // All three configurations exercise an audible return, including
        // Silken's later dry alignment and both PrimeFIR tap families.
        for (name, width, length, split) in [
            ("Silken", 2, 146., true),
            ("PrimeFIR", 1, 128., false),
            ("PrimeFIR", 1, 222., true),
        ] {
            for edge in [0.0625_f32, 0.25, 0.5, 1.] {
                neighbor_at(name, width, edge, edge.next_down(), split, rate);
            }
            for tap in [1., 16., 47., 64.] {
                let edge =
                    ((2_f64 * tap / length).asin() / std::f64::consts::FRAC_PI_2).sqrt() as f32;
                neighbor_at(name, width - 1, edge, edge.next_down(), split, rate);
                if edge < 1. {
                    neighbor_at(name, width - 1, edge, edge.next_up(), split, rate);
                }
            }
        }
    }
}
