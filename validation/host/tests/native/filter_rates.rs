//! Fixed-frequency regressions for filters and their coupled drive stages.
//! Compare the fundamental, since upper harmonics can exceed host Nyquist.
use super::{find, load_small};
use airwindows_host::Vst3;
use std::f64::consts::TAU;

const RATES: [usize; 6] = [44_100, 48_000, 88_200, 96_000, 176_400, 192_000];

#[derive(Clone, Copy)]
enum Preset {
    Default,
    Uniform(f32),
    Split,
}
use Preset::{Default, Split, Uniform};

// Each tuple pins one high-contrast point on the processor's response
// at its design rate. Use 100 ms windows and integral cycle counts.
// The first two windows include startup, conversion and crossover delay.
fn check(cases: &[(&str, Preset, f64, f64)]) {
    check_at(cases, [0.025, 0.013]);
}

fn check_at(cases: &[(&str, Preset, f64, f64)], level: [f64; 2]) {
    for &(name, preset, hz, expected) in cases {
        let d = find(name);
        let mut fx = load_small(d);
        let params: Vec<_> = d
            .params
            .iter()
            .enumerate()
            .map(|(i, p)| match preset {
                Default => p.default,
                Split if d.menu_steps(i) > 0 => 0.75,
                _ if d.menu_steps(i) > 0 => p.default,
                _ if p.name == "Dry/Wet" => 1.,
                Uniform(value) => value,
                Split => [0.57, 0.87, 0.75, 0.24, 0.91, 0.43][i % 6],
            })
            .collect();
        for rate in RATES {
            // The Capacitor pair deliberately measures frequency as a
            // fraction of Fs. Keep 1,507 cycles on a 4,410-frame window.
            let clock = match name {
                "Capacitor" | "Capacitor2" => 44_100,
                _ => rate,
            };
            let n = clock / 10;
            // A ten-pole subsonic high-pass ringing near its cutoff
            // needs a longer warm-up than two 100 ms windows.
            let warm = if hz < 100. { 10 * n } else { 2 * n };
            let phase: Vec<_> = (0..n)
                .map(|i| (TAU * hz * i as f64 / clock as f64).sin_cos())
                .collect();
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let mut l: Vec<_> = phase
                    .iter()
                    .cycle()
                    .take(warm + n)
                    .map(|p| p.0 * level[0])
                    .collect();
                let mut r: Vec<_> = phase
                    .iter()
                    .cycle()
                    .take(warm + n)
                    .map(|p| p.1 * level[1])
                    .collect();
                for (a, b) in l.chunks_mut(511).zip(r.chunks_mut(511)) {
                    process(&mut fx, rate as f64, &params, a, b);
                }
                let mut sin = 0.;
                let mut cos = 0.;
                for (&x, &(a, b)) in l[warm..].iter().zip(&phase) {
                    sin += x * a;
                    cos += x * b;
                }
                let gain = 20. * (2. * sin.hypot(cos) / (n as f64 * level[0])).log10();
                assert!(
                    (gain - expected).abs() < 0.16,
                    "{name} at {rate} Hz, {hz} Hz tone gave {gain} dB, expected {expected}"
                );
                assert!(r.iter().all(|x| x.is_finite()), "{name} at {rate} Hz");
            }
        }
    }
}

#[test]
fn point_retains_the_alternating_detector_spacing() {
    check_at(
        &[
            ("Point", Split, 17_990., 2.16941),
            ("Point", Split, 19_650., 2.28701),
        ],
        [0.5, 0.41],
    );
}

#[test]
fn spatial_corrections_follow_the_same_upper_band_response() {
    check_at(
        &[
            ("Srsly", Split, 19_650., 5.52451),
            ("Srsly2", Uniform(0.68), 19_650., 2.19780),
            ("Srsly3", Uniform(0.68), 19_650., 2.46374),
        ],
        [0.5, 0.41],
    );
}

#[test]
fn the_bezier_peak_clock_preserves_short_compression_cycles() {
    // A single active channel exercises exactly the same sidechain
    // in the linked stereo effect as in either mono instance.
    check_at(
        &[
            ("BeziComp", Split, 170., -32.85668),
            ("BeziCompMono", Split, 170., -32.85668),
        ],
        [0.5, 0.],
    );
}

#[test]
fn driven_treble_follows_the_design_level_through_the_upper_octave() {
    // Distinguish the driven fundamental from harmonics that a slower
    // session cannot reproduce. PrimeFIR's deep stopband is intentional.
    check_at(
        &[
            ("Acceleration", Uniform(0.32), 15070., -27.95208),
            ("Acceleration2", Split, 19650., -24.27358),
            ("Air3", Uniform(0.68), 19650., 10.29919),
            ("Air4", Uniform(0.68), 19650., 3.17758),
            ("Stonefire", Split, 17990., 6.53805),
            // At 48 kHz a native detector would sample only four
            // phases of the first tone and eight of the second.
            ("StoneFireComp", Uniform(0.32), 12000., -17.81568),
            ("StoneFireComp", Uniform(0.32), 18000., -17.80293),
            ("ConsoleMCBuss", Default, 19650., -6.53532),
            ("ConsoleMCChannel", Uniform(0.32), 19650., -12.53936),
            ("ConsoleMDBuss", Default, 19650., -6.53533),
            ("ConsoleMDChannel", Split, 19650., -29.61496),
            ("CrunchyGrooveWear", Uniform(0.68), 19650., -11.74781),
            ("DubPlate", Default, 19650., -9.52224),
            ("PrimeFIR", Default, 19650., -116.47657),
            ("ResEQ2", Split, 19650., -2.66333),
            ("Smooth", Uniform(0.68), 6010., -0.09657),
            ("ToVinyl4", Uniform(0.32), 15070., -27.12007),
            ("GrooveWear", Split, 19650., -66.06642),
            ("Noise", Split, 19650., -33.45440),
        ],
        [0.5, 0.41],
    );
}

#[test]
fn speaker_stack_response_tracks_the_design_grid() {
    check(&[
        ("ChimeyDeluxe", Split, 1390., -29.631),
        ("ChimeyGuitar", Split, 1390., -32.290),
        ("ChimeyGuitar2", Split, 1390., -15.548),
        ("PointyDeluxe", Split, 1390., -16.637),
        ("PointyDeluxe2", Split, 1390., -4.803),
        ("PointyGuitar", Default, 15070., -37.389),
        ("PunchyDeluxe", Split, 1390., -16.633),
        ("PunchyDeluxe2", Split, 1390., -11.489),
        ("PunchyGuitar", Default, 9870., 10.972),
    ]);
}

#[test]
fn saturated_filters_preserve_their_passbands() {
    check(&[
        ("XNotch", Split, 15070., -13.868),
        ("XRegion", Uniform(0.68), 15070., -9.120),
        ("YBandpass", Split, 6010., -13.629),
        ("YHighpass", Split, 6010., -4.028),
        ("YLowpass", Uniform(0.68), 15070., -12.289),
        ("YNotBandpass", Split, 6010., -13.629),
        ("YNotHighpass", Split, 6010., -4.028),
        ("YNotLowpass", Uniform(0.68), 15070., -12.289),
        ("YNotNotch", Default, 15070., -1.606),
        ("YNotch", Default, 15070., -1.606),
        ("ZAcidLowpass", Default, 6010., -37.746),
        ("ZBandpass", Uniform(0.32), 9870., -9.429),
        ("ZBandpass2", Uniform(0.68), 15070., 27.441),
        ("ZHighpass", Split, 1390., 7.015),
        ("ZHighpass2", Split, 1390., 7.036),
        ("ZLowpass", Default, 15070., -30.568),
        ("ZLowpass2", Default, 15070., -30.568),
        ("ZNotch", Default, 6010., 7.097),
        ("ZNotch2", Default, 6010., 7.097),
        ("ZOutputStage", Default, 6010., 0.374),
        ("ZRegion", Uniform(0.68), 15070., 4.043),
        ("ZRegion2", Uniform(0.68), 15070., 4.043),
        ("XLowpass", Uniform(0.68), 6010., -0.085),
    ]);
}

#[test]
fn crossovers_keep_their_gain_at_fixed_frequencies() {
    check(&[
        ("BezEQ", Split, 6010., 0.848),
        ("BezEQ3", Split, 170., -11.840),
        ("BezEQ4", Split, 1390., 10.873),
        ("SmoothEQ", Split, 1390., 2.820),
        ("Isolator2", Split, 9870., -14.796),
        ("Isolator3", Split, 9870., -13.069),
        ("AngleFilter", Split, 1390., -9.306),
        ("Preponderant", Default, 170., -14.272),
    ]);
}

#[test]
fn console_bands_and_exciter_keep_their_bandwidth() {
    check(&[
        ("Parametric", Split, 6010., 2.078),
        ("HipCrush", Uniform(0.68), 15070., -16.736),
        ("Exciter", Split, 15070., 21.905),
    ]);
}

#[test]
fn forecast_and_adaptive_filters_keep_physical_time() {
    check(&[
        ("Lowpass", Default, 15070., -0.000),
        ("Highpass", Uniform(0.68), 170., -17.795),
        ("Holt", Split, 6010., -37.832),
        ("Holt2", Uniform(0.68), 9870., -35.245),
        ("Kalman", Default, 15070., -32.806),
        ("Weight", Uniform(0.68), 170., -0.692),
        ("Wolfbot", Default, 170., 1.815),
    ]);
}

#[test]
fn second_generation_filters_open_and_close_across_the_entire_host_band() {
    for name in ["Lowpass2", "Highpass2"] {
        let mut fx = load_small(find(name));
        for rate in RATES {
            for process in [Vst3::process, Vst3::process_f32] {
                for cutoff in [0., 1.] {
                    fx.reset();
                    // Each alternating lane sees DC. This also probes
                    // frequencies far beyond the old 44.1 kHz clock.
                    let samples: [f64; 257] =
                        std::array::from_fn(|i| if i % 2 == 0 { 0.125 } else { -0.125 });
                    let (mut l, mut r) = (samples, samples.map(|x| -2. * x));
                    process(&mut fx, rate as f64, &[cutoff, 0.5, 1., 1.], &mut l, &mut r);
                    assert_eq!(fx.latency(), 0);
                    let pass = (name == "Lowpass2") == (cutoff == 1.);
                    for (i, x) in samples.into_iter().enumerate() {
                        let expected = if pass { x } else { 0. };
                        assert!(
                            (l[i] - expected).abs() < 1e-7,
                            "{name} {rate} {cutoff} L[{i}]"
                        );
                        assert!(
                            (r[i] + 2. * expected).abs() < 1e-7,
                            "{name} {rate} {cutoff} R[{i}]"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn second_generation_filters_advance_each_bank_every_two_host_frames() {
    for name in ["Lowpass2", "Highpass2"] {
        let mut fx = load_small(find(name));
        for rate in RATES {
            // One low pole at neutral tone and half cutoff has response
            // .5/(1-.5 z^-2). One high pole subtracts that from unity.
            let twice_phase = 2. * TAU * 20_000. / rate as f64;
            let c = twice_phase.cos();
            let numerator = if name == "Lowpass2" {
                0.25
            } else {
                0.5 * (1. - c)
            };
            let four_poles_db = 40. * (numerator / (1.25 - c)).log10();
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let n = rate / 100;
                let mut l: Vec<_> = (0..2 * n)
                    .map(|i| 0.125 * (0.5 * twice_phase * i as f64 + 0.12).sin())
                    .collect();
                let mut r = l.clone();
                for (a, b) in l.chunks_mut(113).zip(r.chunks_mut(113)) {
                    process(&mut fx, rate as f64, &[0.5, 0.5, 1., 1.], a, b);
                }
                let energy = l[n..].iter().map(|x| x * x).sum::<f64>();
                let db = 10. * (128. * energy / n as f64).log10();
                assert!((db - four_poles_db).abs() < 0.001, "{name} {rate}: {db} dB");
            }
        }
    }
}

#[test]
fn driven_stages_keep_their_reference_tone() {
    check(&[
        ("Dirt", Uniform(0.32), 9870., -22.183),
        ("Edge", Uniform(0.32), 9870., -13.931),
        ("Mackity", Default, 6010., -0.091),
        ("MackEQ", Split, 1390., 19.003),
        ("Coils2", Split, 6010., -7.620),
        ("Mastering", Split, 6010., 6.940),
        ("Mastering2", Uniform(0.32), 6010., -3.848),
        ("MasteringMono", Split, 6010., 6.940),
        ("Righteous4", Default, 6010., 1.308),
    ]);
}

#[test]
fn high_branches_keep_host_bandwidth_and_match_bypass_latency() {
    for name in [
        "BiquadStack",
        "Parametric",
        "BiquadHiLo",
        "Exciter",
        "Highpass",
        "Highpass2",
        "Weight",
    ] {
        let d = find(name);
        let mut fx = load_small(d);
        let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
        match name {
            "Exciter" | "Weight" => params[1] = 0.,
            "Highpass" | "Highpass2" => params[0] = 0.,
            _ => {}
        }
        for rate in RATES {
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                // The unmodified Nyquist component would be entirely
                // lost through a lower-clock converter.
                let original: [f64; 1024] =
                    std::array::from_fn(|i| if i % 2 == 0 { 0.125 } else { -0.125 });
                let mut left = original;
                let mut right = original.map(|x| -x);
                process(&mut fx, rate as f64, &params, &mut left, &mut right);
                let delay = fx.latency() as usize;
                assert_eq!(delay, d.latency_at(rate as f64) as usize);
                for (i, (&l, &r)) in left.iter().zip(&right).enumerate() {
                    let x = i.checked_sub(delay).map_or(0., |i| original[i]);
                    assert!(
                        (l - x).abs() < 1e-6 && (r + x).abs() < 1e-6,
                        "{name} at {rate} Hz frame {i} gave {l}, {r}"
                    );
                }
            }
        }
    }
}

#[test]
fn master_limiters_report_the_combined_delay_and_dither_last() {
    for name in ["Mastering", "Mastering2", "MasteringMono"] {
        let d = find(name);
        let mut fx = load_small(d);
        for rate in [
            44_100., 47_933.625, 48_000., 88_200., 96_000., 176_400., 192_000.,
        ] {
            let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
            if name == "Mastering2" {
                params[0] = 0.;
            }
            let mode = params.len() - 1;
            let expected = f64::from(airwindows_dsp::resample::full_window_latency(rate))
                + (rate / 44_100.).ceil();
            for process in [Vst3::process, Vst3::process_f32] {
                for dither in [1., 0.6] {
                    fx.reset();
                    params[mode] = dither;
                    let mut left: [f64; 1024] = std::array::from_fn(|i| {
                        let t = (i as f64 - 384.) * 44_100. / rate;
                        0.125 * (-t * t / 32.).exp()
                    });
                    let mut right = left;
                    for (a, b) in left.chunks_mut(127).zip(right.chunks_mut(127)) {
                        process(&mut fx, rate, &params, a, b);
                    }
                    assert_eq!(fx.latency(), expected as u32);
                    for output in [left, right] {
                        if dither == 1. {
                            let energy = output.iter().map(|x| x * x).sum::<f64>();
                            let center = output
                                .iter()
                                .enumerate()
                                .map(|(i, x)| i as f64 * x * x)
                                .sum::<f64>()
                                / energy;
                            assert!(
                                (center - 384. - expected).abs() < 0.02,
                                "{name} at {rate} Hz, centroid {center}, expected delay {expected}"
                            );
                        } else {
                            assert!(
                                output.iter().all(|x| (x * 8_388_608.).fract() == 0.),
                                "{name} at {rate} Hz quantized before reconstruction"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn biquad_plus_follows_the_native_bilinear_response() {
    let name = "BiquadPlus";
    let d = find(name);
    let magnitude = |mode: usize, hz: f64, rate: usize| {
        let rate = rate as f64;
        let cutoff = 2500.;
        let q = 0.125 * 29.99 + 0.01;
        let u =
            (std::f64::consts::PI * hz / rate).tan() / (std::f64::consts::PI * cutoff / rate).tan();
        let denominator = (1. - u * u).hypot(u / q);
        let numerator = match mode {
            0 => 1.,
            1 => u * u,
            2 => u / q,
            _ => (1. - u * u).abs(),
        };
        20. * (numerator / denominator).log10()
    };
    for (mode, hz) in [(0, 9_870.), (1, 170.), (2, 18_000.), (3, 1_390.)] {
        let mut p = [d.menu_value(0, mode).unwrap() as f32, 0.5, 0.5, 1.];
        for single in [false, true] {
            p[3] = 1.;
            for rate in RATES {
                let gain = super::rates::sine_gain(name, &p, rate, hz, single);
                let expected = magnitude(mode, hz, rate);
                assert!(
                    (gain - expected).abs() < 0.03,
                    "{rate} mode {mode}: {gain} dB, expected {expected}"
                );
            }
            for rate in [96_000, 192_000] {
                for mix in [0., 0.5, 1.] {
                    p[3] = mix;
                    let gain = super::rates::sine_gain(name, &p, rate, 35_000., single);
                    let expected = if mix == 0.5 {
                        0.
                    } else {
                        magnitude(mode, 35_000., rate)
                    };
                    assert!(
                        (gain - expected).abs() < 0.03,
                        "{rate} mode {mode} mix {mix}: {gain} dB, expected {expected}"
                    );
                }
            }
        }
    }
}

#[test]
fn native_equalizers_do_not_add_a_fixed_delay() {
    for name in [
        "Biquad2",
        "BiquadPlus",
        "BiquadHiLo",
        "BiquadStack",
        "Baxandall",
        "Baxandall2",
        "Baxandall3",
    ] {
        let d = find(name);
        let mut fx = load_small(d);
        let mut p: Vec<_> = d.params.iter().map(|p| p.default).collect();
        if matches!(name, "Biquad2" | "BiquadPlus") {
            p[0] = d.menu_value(0, 1).unwrap() as f32;
        }
        for rate in RATES {
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let mut l = [0.; 512];
                let mut r = l;
                l[0] = 0.125;
                r[0] = -0.25;
                process(&mut fx, rate as f64, &p, &mut l, &mut r);
                assert_eq!(fx.latency(), 0);
                assert!(
                    l[0].abs() > 1e-12 && r[0].abs() > 1e-12,
                    "{name} at {rate}: first sample {:?}",
                    [l[0], r[0]]
                );
            }
        }
    }
}

#[test]
fn minimum_corners_do_not_move_up_into_the_bass() {
    for (name, knobs, hz) in [
        ("SmoothEQ", &[0.5, 0.5, 0.9, 0.7, 0.][..], 11.),
        ("BiquadPlus", &[0., 0., 0.28, 1.][..], 8.),
    ] {
        let mut fx = load_small(find(name));
        let mut reference = None;
        for rate in RATES {
            fx.reset();
            let mut signal: Vec<_> = (0..2 * rate)
                .map(|i| 0.1 * (TAU * hz * i as f64 / rate as f64).sin())
                .collect();
            for block in signal.chunks_mut(1024) {
                fx.process(rate as f64, knobs, block, &mut [0.; 1024][..block.len()]);
            }
            let level = 10.
                * (signal[rate..].iter().map(|x| x * x).sum::<f64>() / (0.005 * rate as f64))
                    .log10();
            let design = *reference.get_or_insert(level);
            assert!(
                level.abs() > 1. && (level - design).abs() < 0.02,
                "{name} at {rate} Hz, got {level} dB vs {design} dB"
            );
        }
    }
}

#[test]
fn crossover_bandwidth_and_alternating_poles_keep_their_design_response() {
    check(&[
        ("SmoothEQ2", Split, 15070., 2.5045),
        ("SmoothEQ3", Split, 15070., 0.4595),
        ("Srsly", Uniform(0.68), 9870., -2.7635),
        ("Srsly2", Default, 9870., -1.9070),
        ("Srsly3", Default, 9870., -1.9063),
        ("Focus", Uniform(0.68), 15070., 0.8996),
        ("Infrasonic", Default, 20., -3.0103),
        ("AngleEQ", Split, 15070., 5.9125),
        ("CStrip2", Uniform(0.68), 15070., -27.1570),
        ("CStrip", Uniform(0.32), 9870., -35.1826),
        ("Capacitor", Uniform(0.68), 15070., -40.2374),
        ("Capacitor2", Uniform(0.68), 15070., -39.8189),
        ("Density3", Split, 15070., 4.3560),
        ("EQ", Split, 15070., -0.5307),
        ("Tremolo", Split, 15070., -4.1318),
        ("VoiceTrick", Split, 15070., -31.5810),
        ("Air2", Uniform(0.68), 9870., -2.2756),
        ("Energy2", Split, 9870., 4.8713),
    ]);
}

#[test]
fn weighted_histories_and_recombined_bands_keep_their_design_response() {
    check(&[
        ("ConsoleLAChannel", Split, 15070., 4.0567),
        ("Hull2", Split, 9870., 0.2682),
        ("ResEQ", Uniform(0.32), 15070., -42.9547),
        ("DeNoise", Split, 15070., -0.1731),
        ("FatEQ", Split, 9870., 5.3529),
        ("Pear", Uniform(0.68), 1390., -3.6737),
        ("Pear2", Uniform(0.68), 6010., -4.9970),
        ("PearEQ", Split, 6010., 5.8358),
        ("PearLiteEQ", Split, 6010., 4.8857),
        ("SubTight", Uniform(0.32), 15070., -5.8226),
        ("XBandpass", Uniform(0.68), 9870., -0.9921),
        ("XHighpass", Split, 9870., -10.1911),
        ("Elliptical", Uniform(0.68), 15070., -0.1692),
        ("Hermepass", Uniform(0.68), 170., -8.4542),
    ]);
}

#[test]
fn driven_slew_limiters_and_crossovers_keep_their_design_response() {
    // A quiet test cannot engage the slew limiter or the clipping
    // flags. Use a stationary +6 dBFS sine to measure gain under drive.
    check_at(
        &[
            ("Interstage", Default, 15070., -8.8209),
            ("ConsoleLABuss", Default, 170., -1.6565),
            ("NCSeventeen", Uniform(0.68), 6010., -7.6197),
            ("FatEQ", Uniform(0.68), 9870., -8.0789),
        ],
        [2., 1.7],
    );
}

#[test]
fn character_tones_keep_the_upper_band_with_non_integer_tap_spacing() {
    check(&[
        ("Apicolypse", Split, 15070., 3.0448),
        ("BussColors4", Uniform(0.32), 15070., -20.3691),
        ("Calibre", Split, 15070., 7.2218),
        ("Cider", Split, 15070., 0.3029),
        ("Crystal", Split, 15070., 0.4382),
        ("Elation", Split, 15070., 7.5884),
        ("Luxor", Split, 15070., 6.9406),
        ("Neverland", Split, 15070., -0.9157),
        ("Precious", Split, 15070., -0.1375),
        ("Cabs", Split, 9870., -17.0801),
        ("Coils", Split, 15070., -1.1079),
        ("EveryConsole", Split, 15070., 8.3313),
        ("LRConvolve3", Uniform(0.68), 9870., -5.1701),
        ("SweetWide", Split, 15070., 2.7344),
        ("Wider", Split, 15070., 4.0288),
        ("Cider", Split, 19670., -1.6730),
        ("Precious", Split, 19670., 1.9401),
        ("Calibre", Split, 19670., 12.2484),
    ]);
    check_at(
        &[
            ("Elation", Split, 9870., -13.2394),
            ("Coils", Uniform(0.68), 15070., -2.5198),
            ("LRConvolve3", Uniform(0.68), 9870., -3.0360),
            ("BussColors4", Uniform(0.32), 15070., -21.7762),
            ("Wider", Split, 15070., 0.9477),
        ],
        [2., 1.7],
    );
}

#[test]
fn geometric_mean_and_static_curves_keep_their_instantaneous_output() {
    for (name, controls) in [
        ("LRConvolve", &[][..]),
        ("LRConvolve2", &[0.91]),
        ("SweetWide", &[0.93, 0.87]),
        ("EveryConsole", &[0.72, 0.47, 0.64]),
    ] {
        let d = find(name);
        let mut fx = load_small(d);
        for process in [Vst3::process, Vst3::process_f32] {
            let mut render = |rate| {
                fx.reset();
                assert_eq!(d.latency_at(rate), 0);
                let mut left = [0.625, -0.25, -0.375, 0.75];
                let mut right = [-0.5, -0.375, 0.625, 0.5];
                process(&mut fx, rate, controls, &mut left, &mut right);
                [left, right]
            };
            let at_reference = render(44100.);
            assert!(at_reference[0][0].abs() > 0.1, "{name}");
            for rate in RATES {
                assert_eq!(render(rate as f64), at_reference, "{name} at {rate}");
            }
        }
    }
}

#[test]
fn character_direct_paths_keep_the_host_bandwidth_and_declared_latency() {
    for (name, controls, gain) in [
        ("BussColors4", &[0.5, 0.5, 0.5, 0.][..], 1.),
        ("Elation", &[0., 0.5, 0.5, 0.75], 0.75),
        ("Cider", &[1., 0., 0.5, 1.], 2.25),
        ("Coils", &[0.5, 0.5, 1.], 1.),
        ("LRConvolve3", &[0., 0.], 1.),
        ("Stonefire", &[0.5, 0.5, 0.5, 0.5], 1.),
        (
            "StoneFireComp",
            &[1., 0.5, 0.5, 0.625, 1., 0.5, 0.5, 0.5, 0., 1.],
            1.25_f64.powi(3),
        ),
    ] {
        let d = find(name);
        let mut fx = load_small(d);
        for process in [Vst3::process, Vst3::process_f32] {
            for rate in [88200., 96000., 176400., 192000.] {
                fx.reset();
                let lag = d.latency_at(rate) as usize;
                let input: [f64; 1024] =
                    std::array::from_fn(|i| if i % 2 == 0 { 0.25 } else { -0.25 });
                let mut left = input;
                let mut right = input;
                process(&mut fx, rate, controls, &mut left, &mut right);
                for (i, y) in left[768..].iter().enumerate() {
                    let expected = gain * input[768 + i - lag];
                    assert!(
                        (y - expected).abs() < 2e-5,
                        "{name} at {rate} after {lag}: {y} vs {expected}"
                    );
                }
            }
        }
    }
}

// Creature's low-frequency gain can amplify even input rounding into
// audible tones. Compute the signed cascade from the same native samples
// to separate those tones from any added by a sample-rate converter.
fn creature_image_reference(input: &[f64], params: &[f32], single: bool, rate: usize) -> Vec<f64> {
    let count = match rate {
        48_000 => 26,          // Depth 0.87
        53_970 | 54_000 => 36, // Full Depth
        _ => unreachable!(),
    };
    let mut slew = vec![0.; count];
    let gain = 1. - (1. - f64::from(params[0])).powf(5.);
    let wet = 2. * f64::from(params[2]) - 1.;
    input
        .iter()
        .map(|&x| {
            let x = if single { f64::from(x as f32) } else { x };
            let dry = if x.abs() < 1.18e-23 { 0. } else { x };
            let t = (dry.abs() * (2. / f64::EPSILON) - 1.).clamp(0., 1.);
            let mut sample = dry * (t * t * (3. - 2. * t));
            for stage in &mut slew {
                sample = (*stage + (*stage - sample).sin() * 0.5) * gain;
                *stage = if (sample * 0.5).abs() < 1.18e-23 {
                    0.
                } else {
                    sample * 0.5
                };
            }
            // All three probes have even stage counts and use positive Wet.
            dry * (1. - wet) + sample * wet
        })
        .collect()
}

#[test]
fn gain_cascades_do_not_amplify_conversion_images_into_new_notes() {
    // The carrier level alone can hide an image. At 48 kHz a 19.65 kHz
    // tone also excited Edge at 15.75 kHz, while the phase table added
    // a 270 Hz tone to Creature. At 53.97 kHz the latter folds to DC.
    for (name, params, tone, rate, image, limit) in [
        (
            "Edge",
            &[0.68, 0.68, 0.68, 0.68, 1.][..],
            19_650,
            48_000,
            15_750,
            0.0006,
        ),
        ("Creature", &[0.57, 0.87, 0.75], 9_870, 48_000, 270, 0.0001),
        ("Creature", &[1., 1., 1.], 9_870, 53_970, 0, 0.0001),
        ("Creature", &[1., 1., 1.], 9_870, 54_000, 30, 0.0001),
    ] {
        let d = find(name);
        let hz = rate as f64;
        let n = rate / 10;
        let delay = d.latency_at(hz) as usize;
        assert_eq!(
            delay,
            if name == "Creature" {
                0
            } else {
                2 * (28_usize * rate).div_ceil(44_100) - 1
            }
        );
        for single in [false, true] {
            let (mut left, mut right): (Vec<_>, Vec<_>) = (0..3 * n + delay)
                .map(|i| {
                    let w = 0.5
                        - 0.5
                            * (std::f64::consts::PI * (i as f64 / (rate / 100) as f64).min(1.))
                                .cos();
                    let (a, b) = (TAU * (i % n) as f64 * f64::from(tone) / hz).sin_cos();
                    (0.5 * w * a, 0.41 * w * b)
                })
                .unzip();
            let reference = (name == "Creature").then(|| {
                [&left, &right].map(|input| creature_image_reference(input, params, single, rate))
            });
            let rounded = if single {
                let quantized =
                    |v: &[f64]| v.iter().map(|&x| f64::from(x as f32)).collect::<Vec<_>>();
                let (mut l, mut r) = (quantized(&left), quantized(&right));
                super::render_in_blocks(d, params, false, hz, 127, &mut l, &mut r);
                if name == "Creature" {
                    // The native path dithers after the last stage.
                    let mut noise = airwindows_dsp::noise::Stereo::default();
                    for (a, b) in l.iter_mut().zip(&mut r) {
                        [*a, *b] = noise.output([*a, *b], airwindows_dsp::Precision::Single);
                    }
                }
                Some([l, r])
            } else {
                None
            };
            super::render_in_blocks(d, params, single, hz, 127, &mut left, &mut right);
            for (channel, x) in [left, right].iter().enumerate() {
                if let Some(ref reference) = rounded {
                    for (&v, &expected) in x.iter().zip(&reference[channel]) {
                        assert_eq!(v as f32, expected as f32, "{name} {hz} {channel}");
                    }
                }
                let (mut sine, mut cosine, mut power) = (0., 0., 0.);
                for (i, &v) in x[2 * n + delay..].iter().enumerate() {
                    let (a, b) = (TAU * i as f64 * f64::from(image) / hz).sin_cos();
                    let residual = v - reference
                        .as_ref()
                        .map_or(0., |samples| samples[channel][2 * n + i]);
                    sine += residual * a;
                    cosine += residual * b;
                    power += v * v;
                }
                let scale = if image == 0 { 1. } else { 2. };
                let level = scale * sine.hypot(cosine) / n as f64;
                assert!(
                    level < limit && power > 1e-6 * n as f64,
                    "{name} {rate} Hz channel {channel}, single={single}, {image} Hz {level}, power {power}"
                );
            }
        }
    }
}
