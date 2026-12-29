//! Compare the same passage in seconds and hertz across sample rates.
use super::{find, load};
use airwindows_host::Vst3;
use std::f64::consts::TAU;

const RATES: [usize; 6] = [44100, 48000, 88200, 96000, 176400, 192000];

fn tones(rate: usize) -> Vec<f64> {
    multitone(rate, 0.07, 0.917)
}

fn multitone(rate: usize, level: f64, offset: f64) -> Vec<f64> {
    (0..rate * 3 / 10)
        .map(|i| {
            [50., 230., 1290., 5070., 11030.]
                .iter()
                .enumerate()
                .map(|(n, hz)| {
                    level * (TAU * hz * i as f64 / rate as f64 + n as f64 * offset).sin()
                })
                .sum()
        })
        .collect()
}

fn level(signal: &[f64]) -> f64 {
    10. * (signal.iter().map(|x| x * x).sum::<f64>() / signal.len() as f64).log10()
}

#[test]
fn angle_poles_hold_their_passband_and_depth() {
    for (name, gain) in [("AngleFilter", -7.982), ("Cabs2", 0.035)] {
        let d = find(name);
        let mut fx = load(d);
        let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
        if name == "Cabs2" {
            params.fill(0.32);
        }
        for rate in RATES {
            let input = tones(rate);
            let start = rate / 5;
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let mut left = input.clone();
                let mut right = input.clone();
                for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
                    process(&mut fx, rate as f64, &params, l, r);
                }
                for output in [left, right] {
                    let db = level(&output[start..]) - level(&input[start..]);
                    assert!((db - gain).abs() < 0.01, "{name} at {rate} Hz gave {db} dB");
                }
            }
        }
    }
}

#[test]
fn speaker_tail_rings_then_decays_in_the_same_time() {
    let mut fx = load(find("Cabs2"));
    for rate in RATES {
        for process in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            let mut previous = 0;
            let mut peak = 0f64;
            for (ms, setting, level) in [
                (40, 0.9, 0.5),
                (54, 0.01, 0.5),
                (135, 0.01, 0.),
                (140, 0.01, 0.),
                (205, 0.01, 0.),
                (210, 0.01, 0.),
            ] {
                let end = rate * ms / 1000;
                let mut left = vec![level; end - previous];
                let mut right = left.clone();
                for (l, r) in left.chunks_mut(256).zip(right.chunks_mut(256)) {
                    process(&mut fx, rate as f64, &[setting, 0.], l, r);
                }
                if ms == 140 || ms == 210 {
                    peak = left.into_iter().map(f64::abs).fold(0., f64::max);
                    if ms == 140 {
                        assert!(
                            (0.099..0.104).contains(&peak),
                            "{rate} Hz shortened the tail to {peak}"
                        );
                    }
                }
                previous = end;
            }
            assert!(peak < 0.00003, "{rate} Hz held {peak}");
        }
    }
}

#[test]
fn capacitor_banks_keep_their_230_hz_response_on_their_own_clock() {
    for (name, low) in [
        ("Capacitor", 0),
        ("Capacitor2", 0),
        ("CStrip2", 5),
        ("VoiceTrick", 0),
    ] {
        let d = find(name);
        let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
        params[low] = 0.32;
        if name != "VoiceTrick" {
            params[low + 1] = 0.32;
        }
        let mut fx = load(d);
        for process in [Vst3::process, Vst3::process_f32] {
            let mut reference = None;
            for rate in RATES {
                fx.reset();
                let clock = match name {
                    "Capacitor" | "Capacitor2" => 44_100,
                    _ => rate,
                };
                let mut left: Vec<_> = (0..clock / 5)
                    .map(|i| 0.0625 * (TAU * 230. * i as f64 / clock as f64).sin())
                    .collect();
                let mut right = left.clone();
                for (l, r) in left.chunks_mut(513).zip(right.chunks_mut(513)) {
                    process(&mut fx, rate as f64, &params, l, r);
                }
                let db = level(&left[clock / 10..]);
                let expected = *reference.get_or_insert(db);
                assert!(
                    (db - expected).abs() < 0.01 && db > -65.,
                    "{name} at {rate} Hz gave {db} dB vs {expected}"
                );
            }
        }
    }
}

#[test]
fn capacitor_notch_tracks_one_third_of_the_host_rate() {
    for (name, params) in [
        ("Capacitor", &[1., 0.5, 1.][..]),
        ("Capacitor2", &[1., 0.5, 0.75, 1.][..]),
    ] {
        let mut fx = load(find(name));
        for rate in RATES {
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                // The last high-pass pair sees the same value on every
                // visit at Fs/3. Fs/4 must still pass on the other side.
                let mut left = [0.; 2048];
                let mut right = left;
                for i in 0..left.len() {
                    left[i] = if i % 3 == 0 { 0.25 } else { -0.125 };
                    right[i] = if i % 4 < 2 { 0.1875 } else { -0.1875 };
                }
                for (l, r) in left.chunks_mut(127).zip(right.chunks_mut(127)) {
                    process(&mut fx, rate as f64, params, l, r);
                }
                assert_eq!(fx.latency(), 0);
                assert!((0.09..0.11).contains(&left[0]), "{name} at {rate}");
                assert!(
                    left[1024..].iter().all(|x| x.abs() < 1e-7),
                    "{name} at {rate}"
                );
                let db = level(&right[1024..]);
                let reference = if name == "Capacitor" {
                    -18.7323
                } else {
                    -17.9920
                };
                assert!((db - reference).abs() < 0.01, "{name} at {rate}: {db}");
            }
        }
    }
}

#[test]
fn capacitor2_limits_modulated_feedback_on_negative_peaks() {
    let mut fx = load(find("Capacitor2"));
    for rate in RATES {
        for process in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            let mut left = [-2.; 2048];
            let mut right = [-4.; 2048];
            for i in (1..left.len()).step_by(2) {
                left[i] = -4.;
                right[i] = -2.;
            }
            for (l, r) in left.chunks_mut(127).zip(right.chunks_mut(127)) {
                process(&mut fx, rate as f64, &[1.; 4], l, r);
            }
            // Without the 1.5 limit these coefficients would be 3 and 5.
            // Three high/low pairs, followed by the full Nonlinearity trim.
            let first = ((1. - 1.5) * 1.5_f64).powi(3) * 1.5;
            for (samples, input) in [(&left, -2.), (&right, -4.)] {
                assert!((samples[0] - input * first).abs() < 1e-6);
                assert!(samples.iter().all(|x| x.abs() < 9.), "{rate} Hz");
                assert!(samples[1024..].iter().all(|x| x.abs() < 1e-7), "{rate} Hz");
            }
        }
    }
}

#[test]
fn oxide_records_both_phases_at_the_old_clock_boundaries() {
    for name in ["IronOxideClassic", "IronOxideClassic2", "IronOxide5"] {
        for boundary in [88200., 132300., 176400.] {
            for rate in [boundary - 1., boundary] {
                for offset in 0..4 {
                    for single in [false, true] {
                        super::delay_rates::check_tape_pulse(name, rate, offset, single, false);
                    }
                }
            }
        }
    }
}

#[test]
fn allpass_echoes_keep_their_spacing_and_accept_every_input_phase() {
    for name in ["MV", "MV2"] {
        let mut fx = load(find(name));
        for rate in RATES.into_iter().chain([88199, 132299, 132300, 176399]) {
            for process in [Vst3::process, Vst3::process_f32] {
                for phase in 0..rate.div_ceil(44100) {
                    fx.reset();
                    let mut left = vec![0.; rate / 8];
                    let mut right = left.clone();
                    left[phase] = 0.5;
                    for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
                        process(&mut fx, rate as f64, &[0.04, 1., 0., 1., 1.], l, r);
                    }
                    assert!(right.iter().all(|x| x.abs() < 1e-7));
                    for echo in [1, 2] {
                        if name == "MV" {
                            assert_eq!(fx.latency(), 0);
                            let frame = phase + 2088 * echo;
                            let expected = [0.367806125, -0.180767456][echo - 1];
                            assert!(
                                (left[frame] - expected).abs() < 1e-7,
                                "MV at {rate}, phase {phase}, echo {echo} was {}",
                                left[frame]
                            );
                            continue;
                        }
                        let center = phase + fx.latency() as usize + (2088 * echo * rate) / 44100;
                        let radius = rate / 50;
                        let (i, x) = left[center - radius..center + radius]
                            .iter()
                            .enumerate()
                            .max_by(|(_, a), (_, b)| a.abs().total_cmp(&b.abs()))
                            .expect("nonempty tap search");
                        assert!(
                            x.abs() > 0.01 && i.abs_diff(radius) <= 3 * rate.div_ceil(44100),
                            "{name} at {rate}, phase {phase}, echo {echo} at {} with {x}",
                            center - radius + i
                        );
                    }
                }
            }
        }
    }
}

/// Locate an isolated tap by its peak. An extra two wet samples cover the
/// fractional input window and interpolation without hiding period jumps.
fn check_tap(name: &str, params: &[f32], expected_seconds: f64, tolerance: f64) {
    check_arrival(name, params, expected_seconds, tolerance, 0);
}

fn check_arrival(name: &str, params: &[f32], expected_seconds: f64, tolerance: f64, skip: usize) {
    let mut fx = load(find(name));
    for rate in RATES
        .into_iter()
        .chain([88199, 95999, 132299, 132300, 176399])
    {
        let hz = rate as f64;
        for process in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            let mut left = vec![0.; ((expected_seconds + 0.01) * hz).ceil() as usize];
            let mut right = left.clone();
            left[0] = 0.5;
            for (l, r) in left.chunks_mut(511).zip(right.chunks_mut(511)) {
                process(&mut fx, hz, params, l, r);
            }
            let (i, x) = left[fx.latency() as usize..]
                .iter()
                .enumerate()
                .skip(skip)
                .max_by(|(_, a), (_, b)| a.abs().total_cmp(&b.abs()))
                .expect("nonempty tap search");
            // Enumeration starts after the delay reported by this instance.
            assert_eq!(fx.latency(), find(name).latency_at(hz));
            let t = i as f64 / hz;
            assert!(
                x.abs() > 1e-4 && (t - expected_seconds).abs() <= tolerance,
                "{name} at {rate}, {x} at {t} s, expected {expected_seconds} s"
            );
        }
    }
}

#[test]
fn echo_doubling_and_strip_delays_keep_their_time_in_seconds() {
    let mut p: Vec<_> = find("CStrip").params.iter().map(|p| p.default).collect();
    p[10] = 1.;
    check_tap("CStrip", &p, 700. / 44100., 0.51 / 44100.);
    check_response("Vibrato", &rate_controls("Vibrato"), -1.18549, 0.022);
    check_response("ADT", &rate_controls("ADT"), 2.57109, 0.024);
    // Discard the undelayed input only. Every other echo must
    // arrive at the expected time even across a fractional tap.
    for i in 1..=4 {
        let mut settings = [1., 0., 0., 0., 0.];
        settings[i] = 1.;
        check_arrival(
            "PurestEcho",
            &settings,
            32668.299 * i as f64 / 4. / 44100.,
            1.5 / 44100.,
            1,
        );
    }
    for p in [[1., 1., 1., 0., 0.5, 0.5], [1., 0., 0.5, 1., 1., 0.5]] {
        check_arrival("ADT", &p, 4790. / 44100., 1.5 / 44100., 1);
    }
}

#[test]
fn only_the_third_bright_ambience_keeps_its_time_in_seconds() {
    let mut fx = load(find("BrightAmbience2"));
    for rate in RATES {
        for process in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            let mut l = [0.; 32];
            l[0] = 0.25;
            let mut r = l;
            process(&mut fx, rate as f64, &[0., 0., 0., 1.], &mut l, &mut r);
            assert_eq!(fx.latency(), 0);
            for (channel, tap) in [(l, 5), (r, 7)] {
                for (i, value) in channel.into_iter().enumerate() {
                    let expected = if i == tap { 0.25 } else { 0. };
                    assert!(
                        (value - expected).abs() < 1e-7,
                        "{rate} frame {i} tap {tap}"
                    );
                }
            }
        }
    }
    check_tap(
        "BrightAmbience3",
        &[1., 0., 0., 1.],
        32537. / 44100.,
        3. / 44100.,
    );
}

#[test]
fn bright_ambience2_keeps_the_mixed_treble_response_relative_to_nyquist() {
    let mut fx = load(find("BrightAmbience2"));
    for rate in RATES {
        let hz = rate as f64;
        let input: Vec<_> = (0..rate / 5)
            .map(|i| 0.125 * (TAU * 11030. * i as f64 / 44100.).sin())
            .collect();
        for process in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            let mut left = input.clone();
            let mut right = vec![0.; input.len()];
            for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
                process(&mut fx, hz, &[0.2, 0.2, 0., 0.5], l, r);
            }
            let half = rate / 10;
            let db = level(&left[half..]) - level(&input[half..]);
            assert!((db + 4.589).abs() < 0.8, "{rate} Hz gave {db} dB");
        }
    }
}

#[test]
fn prime_and_chorus_heads_keep_their_movement_in_seconds() {
    // 13 is the first prime panned to the left. At the slowest setting
    // it has advanced once by the time its first echo plays.
    for name in ["StarChild", "StarChild2"] {
        let mut fx = load(find(name));
        for rate in RATES {
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let mut left = vec![0.; rate / 6];
                let mut right = left.clone();
                left[..rate / 44100].fill(2.);
                for (l, r) in left.chunks_mut(511).zip(right.chunks_mut(511)) {
                    process(&mut fx, rate as f64, &[1., 0., 1.], l, r);
                }
                let t = left[fx.latency() as usize..]
                    .iter()
                    // Find the main lobe of the prime echo, excluding the
                    // lower-level skirts of the band-limited impulse.
                    .position(|x| x.abs() > 0.035)
                    .expect("prime echo");
                let ticks = t as f64 * 44100. / rate as f64;
                assert!((ticks - 6118.).abs() < 5., "{name} at {rate}, tap {ticks}");
            }
        }
    }
    check_tap(
        "Chorus",
        &[0., 1., 1.],
        (2. * 8176. * 0.499 + 0.5) / 44100.,
        2. / 44100.,
    );
}

#[test]
fn chorus_modulation_agrees_at_common_wall_clock_positions() {
    for (name, params) in [
        ("Chorus", &[1., 0.7, 1.][..]),
        ("ChorusEnsemble", &[1., 0.7, 1.]),
        ("Ensemble", &[0.32, 0.9, 0.75, 1.]),
    ] {
        let mut fx = load(find(name));
        let mut reference = Vec::new();
        for rate in RATES {
            let hz = rate as f64;
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let mut left: Vec<_> = (0..2 * rate)
                    .map(|i| 0.25 * (TAU * 173. * i as f64 / hz).sin())
                    .collect();
                let mut right = vec![0.; left.len()];
                for (l, r) in left.chunks_mut(509).zip(right.chunks_mut(509)) {
                    process(&mut fx, hz, params, l, r);
                }
                let points: Vec<_> = left
                    .into_iter()
                    .skip(fx.latency() as usize)
                    .step_by(rate / 100)
                    .skip(20)
                    .collect();
                if reference.is_empty() {
                    reference = points;
                } else {
                    let peak = points
                        .iter()
                        .zip(&reference)
                        .map(|(x, y)| (x - y).abs())
                        .fold(0., f64::max);
                    assert!(peak < 0.0001, "{name} at {rate}, peak deviation {peak}");
                }
            }
        }
    }
}

fn check_first_reflection(name: &str, params: &[f32], expected_ms: f64) {
    // Measure the main lobe of a strong impulse. At these settings
    // the reference peak is at least 0.03125. A floor of 1e-5 measures
    // the beginning of the converter window instead of the reflection.
    if matches!(
        name,
        "Verbity" | "Verbity2" | "Chamber" | "CrunchCoat" | "TapeDelay2"
    ) {
        check_onset(name, params, expected_ms, |hz| 0.01 * 44100. / hz);
    } else {
        check_onset(name, params, expected_ms, |_| 1e-5);
    }
}

fn check_onset(name: &str, params: &[f32], expected_ms: f64, threshold: impl Fn(f64) -> f64) {
    let mut lobe = 0.;
    let mut fx = load(find(name));
    for rate in RATES
        .into_iter()
        .chain([88199, 95999, 132299, 132300, 176399, 191999])
    {
        let hz = rate as f64;
        let origin = rate / 100;
        for process in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            let delay = find(name).latency_at(hz) as usize;
            let mut left =
                vec![0.; origin + delay + ((expected_ms + 0.5) * hz / 1000.).ceil() as usize];
            let mut right = left.clone();
            left[origin] = 0.5;
            right[origin] = 0.25;
            for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
                process(&mut fx, hz, params, l, r);
            }
            assert_eq!(fx.latency() as usize, delay);
            let response = &left[origin + delay..];
            // Count the main reflection, not the low-level sidelobes
            // before it. Anchor its level to the original four samples
            // at 44.1 kHz. Keep the exact original threshold there.
            if rate == 44100 && delay == 0 {
                let start = (expected_ms * 44.1).round() as usize;
                lobe = response[start..][..4]
                    .iter()
                    .copied()
                    .map(f64::abs)
                    .fold(0., f64::max);
            }
            let floor = if delay == 0 {
                threshold(hz)
            } else {
                threshold(hz).max(0.2 * lobe * 44100. / hz)
            };
            let first = response
                .iter()
                .position(|x| x.abs() > floor)
                .unwrap_or_else(|| panic!("{name}, lost transient at {rate} Hz"));
            let time = first as f64 * 1000. / hz;
            assert!(
                (time - expected_ms).abs() < 0.1,
                "{name}, first return at {time} ms at {rate} Hz"
            );
        }
    }
}

#[test]
fn changing_the_host_rate_by_one_hertz_cannot_resize_the_tank() {
    for (name, ms) in [
        ("Galactic", 103.878),
        ("Galactic3", 205.215),
        ("Verbity2", 17.551),
    ] {
        let controls: Vec<_> = find(name).params.iter().map(|p| p.default).collect();
        if name.starts_with("Galactic") {
            // The first sweep now uses the same speed range as later
            // cycles. Measure its reflection above the conversion skirts.
            check_onset(name, &controls, ms, |hz| 0.0005 * 44100. / hz);
        } else {
            check_first_reflection(name, &controls, ms);
        }
    }
    check_first_reflection("Verbity", &[0., 0., 0., 1.], 238000. / 44100.);
    check_first_reflection("Chamber", &[0., 0., 0., 0., 1.], 545000. / 44100.);
}

#[test]
fn a_reducer_captures_the_ramp_at_the_clock_crossing() {
    for name in ["DeRez", "DeRez2"] {
        let d = find(name);
        let mut fx = load(d);
        for process in [Vst3::process, Vst3::process_f32] {
            let mut baseline = Vec::new();
            for rate in RATES {
                fx.reset();
                // Compare equal control and capture instants, including
                // the host delay, with both clocks starting at t=0.
                let lag = d.latency_at(rate as f64) as usize;
                let mut l: Vec<_> = (0..rate / 5 + lag + 1)
                    .map(|i| i as f64 / rate as f64)
                    .collect();
                let mut r: Vec<_> = l.iter().map(|x| -x).collect();
                for (i, (a, b)) in l
                    .chunks_mut(rate / 100)
                    .zip(r.chunks_mut(rate / 100))
                    .enumerate()
                {
                    let p = [if i < 10 { 0.25 } else { 0.5 }, 1., 1., 1.];
                    process(&mut fx, rate as f64, &p[..d.params.len()], a, b);
                }
                assert_eq!(fx.latency() as usize, lag);
                let observed: Vec<_> = (1..=20)
                    .map(|i| {
                        let index = i * rate / 100 + lag;
                        [l[index], r[index]]
                    })
                    .collect();
                if baseline.is_empty() {
                    baseline = observed;
                    continue;
                }
                for (a, b) in baseline.iter().flatten().zip(observed.iter().flatten()) {
                    assert!((a - b).abs() < 2e-7, "{name} {rate} Hz {a} vs {b}");
                }
            }
        }
    }
}

#[test]
fn pitch_nasty_preserves_level_dependent_wraps_at_the_design_clock() {
    // Measured from the original 2b01569fd LinuxVST double path, 44.1 kHz.
    // During 100..200 ms of a 997 Hz cosine, measure the component at
    // the selected pitch and the RMS difference between the loud and
    // gain-matched quiet channels. A linear grain fade loses the latter.
    let d = find("PitchNasty");
    let mut fx = load(d);
    for process in [Vst3::process, Vst3::process_f32] {
        for rate in RATES {
            let hz = rate as f64;
            let lag = d.latency_at(hz) as usize;
            let n = rate / 10;
            for (note, bend, grind, speed, carrier, difference) in [
                (0., 0., 0.25, 0.25, 0.1099867, 0.0145231),
                (0., 0.5, 0.5, 0.5, 0.0440033, 0.0341346),
                (0.5, 0.5, 0.5, 1., 0.3197970, 0.1349967),
                (1., 0.5, 2. / 3., 2., 0.0126092, 0.1139220),
                (1., 1., 1., 4., 0.0006248, 0.1708411),
            ] {
                fx.reset();
                let mut l: Vec<_> = (0..2 * n + lag)
                    .map(|i| 0.5 * (TAU * 997. * i as f64 / hz).cos())
                    .collect();
                let mut r: Vec<_> = l.iter().map(|x| 0.1 * x).collect();
                process(
                    &mut fx,
                    hz,
                    &[note, bend, grind, 0., 1., 1.],
                    &mut l,
                    &mut r,
                );
                let (mut sine, mut cosine, mut error) = (0., 0., 0.);
                for i in 0..n {
                    let (a, b) = (TAU * 997. * speed * i as f64 / hz).sin_cos();
                    let index = n + lag + i;
                    sine += a * l[index];
                    cosine += b * l[index];
                    error += (l[index] - 10. * r[index]).powi(2);
                }
                let amplitude = 2. * sine.hypot(cosine) / n as f64;
                let rms = (error / n as f64).sqrt();
                let tolerance = if rate == 44100 { 1e-6 } else { 0.0002 };
                assert!(
                    (amplitude - carrier).abs() < tolerance && (rms - difference).abs() < tolerance,
                    "{rate} Hz {speed}x, carrier {amplitude}, mask difference {rms}"
                );
            }
        }
    }
}

pub(super) fn check_response(name: &str, params: &[f32], expected: f64, tolerance: f64) {
    check_rate_response(name, params, [expected; RATES.len()], tolerance);
}

fn check_rate_response(name: &str, params: &[f32], expected: [f64; RATES.len()], tolerance: f64) {
    let mut fx = load(find(name));
    for (rate, expected) in RATES.into_iter().zip(expected) {
        let input = tones(rate);
        let start = rate / 5;
        for process in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            let mut left = input.clone();
            let mut right = multitone(rate, 0.062, -0.817);
            for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
                process(&mut fx, rate as f64, params, l, r);
            }
            let db = level(&left[start..]) - level(&input[start..]);
            assert!(
                (db - expected).abs() < tolerance,
                "{name} at {rate} Hz gave {db} dB"
            );
        }
    }
}

#[test]
fn wide_rooms_keep_their_reflections_and_level_through_two_clock_conversions() {
    let controls = [0.5, 1., 1., 0., 1.];
    for (name, ms, gain) in [("VerbThic", 2.494, -2.238), ("VerbTiny", 12.608, 3.289)] {
        check_first_reflection(name, &controls, ms);
        check_response(name, &controls, gain, 0.1);
    }
}

#[test]
fn a_room_keeps_its_predelay_and_first_echo_in_seconds() {
    for (name, controls, ms) in [
        (
            "MatrixVerb",
            &[0.68, 0.68, 0.68, 0.68, 0.68, 0.68, 1.][..],
            86.961,
        ),
        ("Reverb", &[0.68, 1.], 102.789),
    ] {
        check_first_reflection(name, controls, ms);
    }
}

#[test]
fn echojam_does_not_lose_a_frame_to_reciprocal_rounding() {
    // Repeatedly adding 1/9 or 1/11 can put n terms one ulp above
    // unity. The intended strict crossing still takes n + 1 frames.
    // Pattern 8's earliest left path is 19 + 31 + 47 + 67 updates.
    const PULSE: usize = 128;
    for n in [9, 11] {
        let period = n + 1;
        let capture = PULSE.div_ceil(period) * period;
        let first = capture + (19 + 31 + 47 + 67) * period + 1;
        for rate in [44_100., 96_000., 192_000.] {
            let speed = (1. / (n as f64 + 0.25)).powf(44_100. / rate) as f32;
            for single in [false, true] {
                let mut l = vec![0.; first + 64];
                let mut r = l.clone();
                l[PULSE] = 0.25;
                super::render_in_blocks(
                    find("Echojam"),
                    &[0.5, 0.6, speed, 1.],
                    single,
                    rate,
                    73,
                    &mut l,
                    &mut r,
                );
                let actual = l.iter().position(|x| x.abs() > 1e-8);
                assert_eq!(actual, Some(first), "{rate} Hz, divisor {n}");
            }
        }
    }
}

#[test]
fn native_rooms_count_host_frames_and_echojam_subdivides_them() {
    // First return relative to frame 128. At Slow speed Echojam takes
    // larger steps as the rate increases, changing both delay and tone.
    for (name, params, frames) in [
        // Both versions use a 47-sample multiplier on the shortest path.
        // The minimum room size fell from ten to one in version two.
        ("Infinity", &[1., 0., 0., 1.][..], [470; 6]),
        ("Infinity", &[1., 0.68, 0.68, 1.], [2425; 6]),
        ("Infinity", &[1., 0., 1., 1.], [4700; 6]),
        ("Infinity2", &[1., 0., 0., 0., 0., 1.], [47; 6]),
        ("Infinity2", &[1., 1., 0., 0., 0., 1.], [4700; 6]),
        ("Infinity2", &[0.68, 0.68, 0.68, 0.68, 0.68, 1.], [2197; 6]),
        (
            "NonlinearSpace",
            &[0.3, 0.68, 0.68, 0.68, 0.68, 1.],
            [2114; 6],
        ),
        ("NonlinearSpace", &[1., 0.5, 0.5, 0.5, 0.5, 1.], [4605; 6]),
        (
            "Echojam",
            &[0.5, 0.68, 0.68, 1.],
            [329, 329, 494, 494, 823, 989],
        ),
        (
            "Echojam",
            &[0.5, 0.32, 0.32, 1.],
            [657, 657, 1643, 1973, 15810, 23470],
        ),
    ] {
        let mut fx = load(find(name));
        for (rate, first) in RATES.into_iter().zip(frames) {
            for render in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let mut left = vec![1e-12; 128 + first + 16];
                let mut right = left.clone();
                left[128] = 0.5;
                right[128] = 0.25;
                for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
                    render(&mut fx, rate as f64, params, l, r);
                }
                assert_eq!(fx.latency(), 0);
                let actual = left[128..].iter().position(|x| x.abs() > 1e-8);
                assert_eq!(actual, Some(first), "{name} at {rate}, {params:?}");
            }
        }
    }
    for (speed, db) in [
        (0.68, [-9.523, -6.225, -11.474, -7.601, -9.121, -9.555]),
        (0.32, [-11.241, -12.071, -11.728, -13.614, -20.327, -24.946]),
    ] {
        check_rate_response("Echojam", &[0.5, speed, speed, 1.], db, 0.1);
    }
}

#[test]
fn pitch_windows_hold_their_attack_and_unison_phase() {
    check_first_reflection("TripleSpread", &[0.68, 0.68, 1.], 149.909);
    check_first_reflection("GlitchShifter", &[0.68, 0.68, 0.68, 0.68, 1.], 84.717);
    check_response("TripleSpread", &[0.5; 3], -0.67, 0.03);
    check_response("GlitchShifter", &[0.5, 0.5, 0.5, 0., 0.5], -0.67, 0.03);
}

#[test]
fn pattern_reverbs_keep_their_first_reflection_and_level() {
    check_response("CansAW", &[1.], -1.737, 0.06);
    for (name, p, ms, db, tol) in [
        ("WoodenBox", &[0.5, 0.68, 1.][..], 1.451, -1.281, 0.1),
        ("WoodenChest", &[0., 0.68, 1.], 2.857, -2.377, 0.3),
        ("Cans", &[0.5, 0.32, 0.32, 0.32, 1.], 6.304, -4.381, 0.02),
        ("Cans", &[0.5, 0.68, 0.68, 0.68, 1.], 0.045, 0.185, 0.1),
    ] {
        check_first_reflection(name, p, ms);
        check_response(name, p, db, tol);
    }
}

#[test]
fn subdivided_room_clocks_preserve_the_first_arrival() {
    let near = &[0.5, 0.5, 0.5, 1., 0., 1.][..];
    let plate = &[1., 0.25, 1., 0., 1.][..];
    for (name, p, ms) in [
        ("kAlienSpaceship", near, 9.342),
        ("kCathedral5", near, 2.902),
        ("kStation", near, 1.088),
        ("kGuitarHall2", near, 2.268),
        ("kWoodRoom", near, 0.907),
        ("kCathedral4", &[0.5, 1., 0.5, 1., 0., 1.], 270.249),
        ("kPlate140", plate, 11.610),
        ("kPlate240", plate, 11.655),
        ("TakeCare", &[0., 0., 0., 0., 0.5, 0., 1., 1.], 325.079),
        ("TakeCare", &[0., 0., 0., 0., 0.7, 0., 1., 1.], 541.769),
        (
            "TakeCare",
            &[0.15, 0.5, 0.5, 0.5, 0.5, 0.5, 1., 1.],
            457.687,
        ),
    ] {
        check_first_reflection(name, p, ms);
    }
    // These two diffuse attacks start below -100 dBFS. Account for
    // the duration of a one-sample impulse when locating their onset.
    let threshold = |hz: f64| 1e-6 * 44100. / hz;
    check_onset("kBeyond", &[0.5, 1., 0.5, 1., 0., 1.], 96.689, threshold);
    check_onset("VerbSixes", &[], 399.274, threshold);
}

#[test]
fn room_subdivisions_preserve_level_and_predelay_in_seconds() {
    for (name, p, ms, db) in [
        ("CreamCoat", &[0.5, 0.3, 1., 0., 1.][..], 17.506, 0.876),
        ("CreamCoat", &[0.5, 0.3, 0.43, 0., 1.], 26.213, -2.363),
        ("kCathedral3", &[1., 0.25, 1., 0., 1.], 23.492, -0.618),
        ("kCathedral3", &[1., 0.25, 0.43, 0., 1.], 35.193, -7.061),
        ("kCosmos", &[0.5, 1., 0.5, 1., 0., 1.], 77.460, 1.780),
        ("kCosmos", &[0.5, 1., 0.5, 1., 0.1, 1.], 145.488, -2.184),
        ("kGuitarHall", &[1., 0.25, 1., 0., 1.], 16.735, -0.395),
        ("kGuitarHall", &[1., 0.25, 0.43, 0., 1.], 25.057, -12.100),
    ] {
        check_first_reflection(name, p, ms);
        check_response(name, p, db, 0.15);
    }
}

#[test]
fn coat_tanks_keep_their_design_rate() {
    check_first_reflection("ClearCoat", &[0.5, 1.], 8.753);
    check_first_reflection("CrunchCoat", &[0.5, 0., 1., 1.], 8.934);
    check_response("ClearCoat", &[0.5, 1.], 8.466, 0.4);
    check_response("CloudCoat", &[0.5, 0.5, 1.], 12.022, 0.17);
}

#[test]
fn classic_rooms_keep_their_onset_predelay_and_passband() {
    let plate = &[1., 0.5, 1., 0., 1.][..];
    for (name, params, first, db, tolerance) in [
        ("kPlateA", plate, 4.649, 4.606, 0.04),
        ("kPlateB", plate, 5.624, -4.652, 0.2),
        ("kPlateC", plate, 2.834, 6.813, 0.08),
        ("kPlateD", plate, 4.422, 0.877, 0.32),
        ("kCathedral", &[1.], 31.61, -5.878, 0.13),
        ("kCathedral2", &[1.], 22.993, -2.172, 0.04),
        ("kChamberAR", &[1., 0., 0.5, 0., 1.], 14.127, -0.497, 0.15),
    ] {
        check_first_reflection(name, params, first);
        check_response(name, params, db, tolerance);
        if name.starts_with("kPlate") {
            check_first_reflection(name, &[1., 0.5, 1., 1., 1.], first + 500.);
        }
    }
    check_first_reflection("kChamberAR", &[1., 1., 0.5, 0., 1.], 1001.791);
}

#[test]
fn doubler_timing_keeps_the_wet_voice_in_phase_at_unison() {
    // Measure the main lobe of the two fractional delay reads.
    check_onset("Doublelay", &[0.5, 1., 1., 0., 1.], 1000., |_| 0.05);
    for (name, p) in [
        ("Doublelay", &[0.5, 0., 0., 0., 0.5][..]),
        ("StereoDoubler", &[0.5, 0.5][..]),
    ] {
        check_response(name, p, -0.67, 0.03);
        // A whole-sample error can carve a notch into a half-wet
        // signal while a fully wet reading still looks correct.
        let mut fx = load(find(name));
        for rate in RATES {
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let hz = rate as f64;
                let dry: Vec<_> = (0..rate / 5)
                    .map(|i| 0.2 * (TAU * 5070. * i as f64 / hz).sin())
                    .collect();
                let mut l = dry.clone();
                let mut r = l.clone();
                for (a, b) in l.chunks_mut(512).zip(r.chunks_mut(512)) {
                    process(&mut fx, hz, p, a, b);
                }
                let start = rate / 10;
                for ch in [l, r] {
                    let change = level(&ch[start..]) - level(&dry[start..]);
                    assert!(
                        (change + 0.65).abs() < 0.015,
                        "{name} {rate} Hz, {change} dB"
                    );
                }
            }
        }
    }
}

#[test]
fn galactic2_damping_and_decay_use_the_tank_clock() {
    check_first_reflection("Galactic2", &[1., 0.5, 0., 1.], 46.04);
    check_first_reflection("Galactic2", &[1., 0.5, 1., 1.], 46.11);
}

#[test]
fn stage_reflections_keep_their_arrival_in_seconds() {
    check_first_reflection("kCyberCity", &[0.5, 1., 1.], 15.5);
    // kRockstar and VerbSevens specify 48 kHz, including at hosts
    // below that rate. The slower derez settings keep their subdivisions.
    check_first_reflection("kRockstar", &[0.5, 1., 1., 1.], 239000. / 48000.);
    check_first_reflection("kRockstar", &[0.5, 0.45, 0.68, 1.], 477000. / 48000.);
    check_first_reflection("kRockstar2", &[0.5, 1., 1., 0.25, 1.], 253000. / 48000.);
    check_first_reflection("kRockstar2", &[0.5, 0.45, 0.68, 0.25, 1.], 506000. / 48000.);
    check_first_reflection("VerbSevens", &[], 1275000. / 48000.);
}

#[test]
fn tape_heads_keep_their_delay_in_seconds_and_accept_off_tick_impulses() {
    for (name, motion, short, long, gain) in [
        ("TapeDelay2", 0., 76.916, 315.172, -4.022),
        ("PitchDelay", 0.5, 95.215, 379.025, -9.909),
    ] {
        let params = |speed| [speed, 0., 0.5, 0.32, motion, 1.];
        check_first_reflection(name, &params(1.), short);
        check_first_reflection(name, &params(0.68), long);
        check_response(name, &params(1.), gain, 0.36);
    }
}

#[test]
fn parallel_resonators_preserve_treble_and_dry_phase() {
    for (name, slot, gain) in [
        ("Air2", 0, 8.32),
        ("Air2", 1, 0.95),
        ("Energy2", 0, 5.66),
        ("Energy2", 1, 0.89),
    ] {
        let d = find(name);
        let mut fx = load(d);
        for rate in RATES
            .into_iter()
            .chain([88199, 95999, 132299, 132300, 176399, 191999])
        {
            let hz = rate as f64;
            let direct = if rate == 44100 {
                0
            } else {
                2 * (24 * rate).div_ceil(44100)
            };
            for render in [Vst3::process, Vst3::process_f32] {
                let mut controls: Vec<_> = d.params.iter().map(|p| p.default).collect();
                if name == "Air2" {
                    controls[4] = 0.75;
                }
                fx.reset();
                let mut l = vec![0.; direct + 300];
                let mut r = l.clone();
                l[58] = 0.5;
                r[135] = -0.25;
                for (x, y) in l.chunks_mut(61).zip(r.chunks_mut(61)) {
                    render(&mut fx, hz, &controls, x, y);
                }
                assert_eq!(fx.latency() as usize, direct);
                for (x, i, level) in [(&l, 58, 0.5), (&r, 135, -0.25)] {
                    assert!((x[direct + i] - level).abs() < 1e-6, "{name} dry at {hz}");
                    assert_eq!(x.iter().filter(|s| s.abs() > 1e-5).count(), 1);
                }
                controls[slot] = 0.85;
                fx.reset();
                let mut l: Vec<_> = (0..rate / 10 + 1024)
                    .map(|i| 0.07 * (TAU * 18170. * i as f64 / hz).sin())
                    .collect();
                let mut r = l.clone();
                let reference = level(&l[1024..]);
                for (x, y) in l.chunks_mut(257).zip(r.chunks_mut(257)) {
                    render(&mut fx, hz, &controls, x, y);
                }
                let db = level(&l[1024..]) - reference;
                assert!(
                    (db - gain).abs() < 0.03,
                    "{name} band {slot} at {hz} gain {db}"
                );
            }
        }
    }
}

// A broadband average can hide cancellation between parallel bands.
pub(super) fn sine_gain(name: &str, params: &[f32], rate: usize, hz: f64, single: bool) -> f64 {
    let mut fx = load(find(name));
    let mut left: Vec<_> = (0..rate * 3 / 10)
        .map(|i| 0.025 * (TAU * hz * i as f64 / rate as f64).sin())
        .collect();
    let mut right = left.clone();
    let start = rate / 5;
    let input = level(&left[start..]);
    let render = if single {
        Vst3::process_f32
    } else {
        Vst3::process
    };
    for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
        render(&mut fx, rate as f64, params, l, r);
    }
    level(&left[start..]) - input
}

#[test]
fn nyquist_filters_hold_both_sides_of_the_response_in_host_samples() {
    for name in [
        "Biquad",
        "BiquadDouble",
        "BiquadTriple",
        "BiquadOneHalf",
        "BiquadStereo",
        "BiquadNonLin",
    ] {
        let d = find(name);
        let mut controls = vec![0.68; d.params.len()];
        controls[0] = if name == "BiquadStereo" {
            2. / 3.
        } else {
            0.625
        };
        assert_eq!(d.unit(1), "% Nyquist");
        let frequency = |hz: f64, rate: usize| {
            let text = format!("{} % Nyquist", 200. * hz / rate as f64);
            d.parse_display(1, &text).unwrap() as f32
        };
        controls[1] = frequency(5250., 44100);
        // Nonlinear displays have always used a normalized port. Preserve
        // the numeric values of existing CLAP and LV2 automation.
        assert_eq!(d.params[1].host_value(0.25), 0.25);
        assert_eq!(d.params[1].lv2_range(), None);
        *controls.last_mut().unwrap() = 1.;
        for hz in [4650., 5250., 6000., 16800.] {
            let design = sine_gain(name, &controls, 44100, hz, false);
            if hz == 5250. || (name == "BiquadOneHalf" && hz == 16800.) {
                assert!(
                    design.abs() < 0.02,
                    "missing {name} passband at {hz}: {design}"
                );
            }
            for rate in RATES {
                assert_eq!(d.latency_at(rate as f64), 0, "{name} at {rate}");
                let scaled = hz * rate as f64 / 44100.;
                let measured = sine_gain(name, &controls, rate, scaled, true);
                assert!(
                    (design - measured).abs() < 0.04,
                    "{name} {rate} {hz}: {measured} vs {design}"
                );
            }
        }
        // The dry path stays flat. The high-pass still filters the
        // ultrasonic signal, including OneHalf’s reflected low-pass.
        controls[0] = if name == "BiquadOneHalf" { 0. } else { 0.35 };
        for rate in [96000, 192000] {
            controls[1] = frequency(5250., rate);
            for mix in if name == "BiquadNonLin" {
                &[0.5][..]
            } else {
                &[0.5, 1.][..]
            } {
                *controls.last_mut().unwrap() = *mix;
                let db = sine_gain(name, &controls, rate, 30200., false);
                let expected = if *mix == 0.5 {
                    0.
                } else {
                    sine_gain(name, &controls, 44100, 30200. * 44100. / rate as f64, false)
                };
                assert!(
                    (db - expected).abs() < 0.01,
                    "{name} at {rate}, mix {mix}: {db} vs {expected}"
                );
            }
        }
    }
}

#[test]
fn mci_treble_recombines_at_the_96k_design_level() {
    for (params, hz, expected) in [
        ([0.5, 0.25, 0., 0.5, 0.5, 0.5], 15070., -1.47185),
        ([0.68; 6], 6010., -1.85443),
        ([0.68; 6], 15070., -0.75518),
    ] {
        for rate in RATES {
            for single in [false, true] {
                let gain = sine_gain("ConsoleMCChannel", &params, rate, hz, single);
                assert!(
                    (gain - expected).abs() < 0.4,
                    "{rate} Hz at {hz} gave {gain}"
                );
            }
        }
    }
}

#[test]
fn resonant_eq_and_bass_keep_their_design_gain() {
    let mut resonances = [0.68; 9];
    resonances[8] = 1.;
    check_response("ResEQ", &resonances, -16.9545, 0.03);
    check_response("ToneSlant", &[0.68; 2], 1.9415, 0.003);
    check_response("ResEQ2", &[0.68; 2], 3.18624, 0.01);
    check_response("SubTight", &[0.32; 2], 7.2597, 0.04);
    check_response("Pear", &[0.68; 3], -2.2642, 0.01);
    check_response("Pear2", &[0.68; 4], -1.5414, 0.03);
    check_response("ConsoleMDChannel", &[0.68; 6], 1.0536, 0.015);
    check_response("ConsoleMCChannel", &[0.68; 6], 1.64275, 0.045);
    check_response("ConsoleMCBuss", &[0.68], -5.46451, 0.01);
}

#[test]
fn moving_heads_keep_the_design_drive_and_lag() {
    check_response("Discontinuity", &[0.68], -1.0088, 0.012);
    check_response("Discontapeity", &[0.68], 5.3159, 0.009);
}

pub(super) fn rate_controls(name: &str) -> Vec<f32> {
    let d = find(name);
    d.params
        .iter()
        .enumerate()
        .map(|(i, p)| {
            if d.menu_steps(i) > 0 {
                p.default
            } else if p.name == "Dry/Wet" {
                1.
            } else {
                0.68
            }
        })
        .collect()
}

#[test]
fn amplifier_and_modulation_clocks_keep_the_design_response() {
    // Full-wet guitar measurements use the 96 kHz preamp with the
    // original two-frame cabinet cadence. Other entries use 44.1 kHz.
    for (name, gain, limit) in [
        ("Apicolypse", 8.7024, 0.01),
        ("BigAmp", 7.688647, 0.005),
        ("BussColors4", 16.7114, 0.01),
        ("Cabs", -10.115, 0.02),
        // Calibre and Luxor saturate the direct signal at the
        // session rate. The folded harmonics differ from 44.1 kHz
        // by up to 0.016 dB RMS. filter_rates checks the individual
        // tone levels, including the top octave, independently.
        ("Calibre", 8.0072, 0.02),
        ("Cider", 8.6795, 0.02),
        ("CrickBass", 10.639301, 0.005),
        ("Crystal", 9.2865, 0.01),
        ("Elation", 5.9991, 0.01),
        ("FireAmp", 2.500635, 0.005),
        ("GrindAmp", 6.880409, 0.005),
        ("LeadAmp", 0.420171, 0.005),
        ("LilAmp", 2.915562, 0.005),
        ("Luxor", 8.3787, 0.02),
        ("MidAmp", -0.064873, 0.005),
        ("Neverland", 8.9842, 0.01),
        ("Precious", 8.8361, 0.02),
        ("StereoChorus", -0.3689, 0.05),
        ("StereoEnsemble", -1.9067, 0.15),
    ] {
        check_response(name, &rate_controls(name), gain, limit);
    }
    compare_neighbors(
        &["Cabs", "StereoEnsemble", "StereoChorus"],
        &[88200, 132300, 176400],
        0.01,
    );
}

fn compare_neighbors(names: &[&str], boundaries: &[usize], limit: f64) {
    for &rate in boundaries {
        let signals = [rate - 1, rate].map(|hz| (hz, tones(hz), multitone(hz, 0.062, -0.817)));
        for &name in names {
            let d = find(name);
            let mut fx = load(d);
            let params = rate_controls(name);
            for process in [Vst3::process, Vst3::process_f32] {
                let [a, b] = signals.each_ref().map(|(hz, signal, side)| {
                    fx.reset();
                    let mut left = signal.clone();
                    let mut right = side.clone();
                    for (l, r) in left.chunks_mut(512).zip(right.chunks_mut(512)) {
                        process(&mut fx, *hz as f64, &params, l, r);
                    }
                    let start = left.len() - hz / 10;
                    assert!(left.iter().chain(&right).all(|x| x.is_finite()));
                    level(&left[start..]) - level(&signal[start..])
                });
                assert!((a - b).abs() < limit, "{name} at {rate} Hz, {a} to {b} dB");
            }
        }
    }
}

#[test]
fn a_one_hz_change_does_not_switch_filter_histories() {
    compare_neighbors(
        &[
            "Hype",
            "Console8BussHype",
            "Console8SubHype",
            "Console8ChannelHype",
            "Console8LiteBuss",
            "Console8LiteChannel",
            "Console8BussIn",
            "Console8ChannelIn",
            "Console8SubIn",
            "ConsoleMCChannel",
            "ConsoleMDChannel",
            "ConsoleLAChannel",
            "Hull2",
            "ResEQ2",
            "Pear",
        ],
        &[88200, 132300, 176400],
        0.01,
    );
    compare_neighbors(
        &[
            "ConsoleHBuss",
            "ConsoleHPre",
            "ConsoleHChannel",
            "ConsoleX2Pre",
            "ConsoleX2Channel",
            "ConsoleX2Buss",
        ],
        &[88200, 176400],
        0.16,
    );
}

#[test]
fn peak_detectors_and_triggered_oscillators_keep_their_design_clock() {
    let checks = [
        ("Surge", -25.1121),
        ("SurgeMono", -8.3748),
        ("SurgeTide", -9.2836),
        ("SurgeTideMono", -26.7555),
        ("BrassRider", 4.6925),
        ("OrbitKick", -9.3280),
        ("OrbitKickMono", -9.3280),
    ];
    for (name, level) in checks {
        // The filter adds about 0.55 ms in the detector only. During
        // the Surge gain null that moves the last 100 ms by 0.16 dB.
        let tolerance = match name {
            "Surge" => 0.18,
            "SurgeTideMono" => 0.09,
            "SurgeTide" => 0.06,
            _ => 0.04,
        };
        check_response(name, &rate_controls(name), level, tolerance);
    }
    // The five-tone peak barely crosses the kick threshold. Starting
    // the detector at a different phase could miss the entire trigger.
    compare_neighbors(&checks.map(|x| x.0), &[88200, 96000, 176400], 0.012);
}

#[test]
fn slew_monitors_differentiate_at_their_own_rate() {
    for (name, mode) in [
        ("SlewOnly", 0),
        ("Ditherbox", 22),
        ("Monitoring", 3),
        ("Monitoring2", 3),
        ("Monitoring3", 3),
        ("SlewSonic", 0),
    ] {
        let d = find(name);
        let mut fx = load(d);
        let controls = match name {
            "SlewOnly" => Vec::new(),
            "SlewSonic" => vec![0.5, 1. / 3.],
            _ => vec![d.menu_value(0, mode).unwrap() as f32],
        };
        for rate in RATES {
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let mut l =
                    std::array::from_fn::<_, 512, _>(|i| i as f64 * 0.001 * 44100. / rate as f64);
                let mut r = l.map(|x| -x);
                process(&mut fx, rate as f64, &controls, &mut l, &mut r);
                let reference = match name {
                    "SlewOnly" => rate as f64,
                    "SlewSonic" => 96000.,
                    _ => 44100.,
                };
                let expected = 0.001 * std::f64::consts::LN_10 * 44100. / reference;
                for i in 384..512 {
                    assert!(
                        (l[i] - expected).abs() < 1e-6 && (r[i] + expected).abs() < 1e-6,
                        "{name} at {rate} Hz: {} and {}",
                        l[i],
                        r[i]
                    );
                }
            }
        }
    }
}

#[test]
fn state_variable_centers_track_frequency_and_modulation_in_hertz() {
    for (name, gain) in [
        ("Dattorro", -10.187),
        ("Suzan", -23.310),
        ("Donut", -16.920),
    ] {
        check_response(name, &rate_controls(name), gain, 0.12);
    }
    compare_neighbors(&["Dattorro", "Donut", "Suzan"], &[88200, 176400], 0.01);
}

#[test]
fn a_short_kick_hits_the_threshold_on_the_same_design_sample() {
    for name in ["OrbitKick", "OrbitKickMono"] {
        let mut fx = load(find(name));
        let controls = [0.5, 0.5, 0.6, 0.4, 0.5, 1.0];
        for rate in RATES {
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let mut left = (0..rate / 20)
                    .map(|i| {
                        let t = i as f64 / rate as f64;
                        0.5 * (-((t - 0.010) / 0.0005).powi(2)).exp()
                    })
                    .collect::<Vec<_>>();
                let mut right = left.clone();
                for (l, r) in left.chunks_mut(127).zip(right.chunks_mut(127)) {
                    process(&mut fx, rate as f64, &controls, l, r);
                }
                let onset = left
                    .iter()
                    .position(|x| x.abs() > 0.001)
                    .expect("missing kick");
                let delay = f64::from(fx.latency()) / rate as f64;
                // 0.5 exp(-x²) crosses 0.125 at x = -sqrt(ln(4)).
                let crossing = 0.010 - 0.0005 * 4.0_f64.ln().sqrt();
                assert!(
                    (onset as f64 / rate as f64 - delay - crossing).abs() < 2. / 44100.,
                    "{name} at {rate} Hz: onset at frame {onset}"
                );
                assert!(
                    left[rate / 50..].iter().any(|x| x.abs() > 0.01),
                    "{name} {rate}"
                );
            }
        }
    }
}

#[test]
fn driven_filter_cutoffs_and_levels_stay_calibrated() {
    for (name, gain, tolerance) in [
        ("XLowpass", -3.5703, 0.002),
        ("XBandpass", 11.6874, 0.002),
        ("XHighpass", 0.7663, 0.002),
        ("XNotch", 12.2244, 0.2),
        ("XRegion", 7.5509, 0.12),
        ("ZRegion", 7.8438, 0.68),
        ("ZRegion2", 7.8438, 0.68),
        ("ZLowpass", 27.2610, 0.1),
        ("ZLowpass2", 27.2610, 0.1),
        ("ZHighpass", 21.5407, 0.87),
        ("ZHighpass2", 22.8377, 0.43),
        ("ZNotch", 25.1972, 0.31),
        ("ZNotch2", 25.1972, 0.31),
        ("ZBandpass", 23.5577, 0.55),
        ("ZBandpass2", 24.4121, 0.55),
    ] {
        check_response(name, &rate_controls(name), gain, tolerance);
    }
    // Default XHighpass rejects the audible band below its 20 kHz
    // corner. Moving the host Nyquist point used to add 22 dB here.
    check_response("XHighpass", &[0.5, 1., 0., 1.], -40.189, 0.002);
}

#[test]
fn nonlinear_x_filters_align_unmodified_dry_audio_with_the_feedback_path() {
    for name in ["XLowpass", "XHighpass", "XBandpass"] {
        let d = find(name);
        let mut fx = load(d);
        for rate in RATES.into_iter().chain([44101, 88199, 132299]) {
            let delay = if rate == 44100 {
                0
            } else {
                2 * (24 * rate).div_ceil(44100) - 1
            };
            assert_eq!(d.latency_at(rate as f64) as usize, delay);
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let mut l = vec![0.; delay + 384];
                let mut r = l.clone();
                l[31] = 0.5;
                r[63] = -0.25;
                for (x, y) in l.chunks_mut(31).zip(r.chunks_mut(31)) {
                    process(&mut fx, rate as f64, &[0.5, 0.75, 0.6, 0.], x, y);
                }
                assert_eq!(fx.latency() as usize, delay);
                for (data, pos, level) in [(&l, 31, 0.5), (&r, 63, -0.25)] {
                    assert!((data[delay + pos] - level).abs() < 1e-6, "{name} at {rate}");
                    assert_eq!(data.iter().filter(|s| s.abs() > 1e-5).count(), 1);
                }
            }
        }
    }
}

#[test]
fn bass_dividers_and_noise_sequences_keep_their_rate_and_level() {
    let checks = [
        ("BassAmp", 12.607, 0.09),
        ("BassKit", 3.6833, 0.021),
        ("FathomFive", 8.2876, 0.012),
        ("DubCenter", 7.4101, 0.012),
        ("DubSub", 7.5376, 0.012),
        ("Texturize", -7.4204, 0.004),
        ("TexturizeMS", -1.3366, 0.004),
        ("DarkNoise", 3.7532, 0.1),
    ];
    for (name, level, tol) in checks {
        check_response(name, &rate_controls(name), level, tol);
    }
    // A change of just one hertz used to change the number of
    // random draws or flip the polarity of the subharmonic.
    compare_neighbors(
        &checks.map(|x| x.0),
        &[88200, 132300, 176400, 192000],
        0.012,
    );
    for (name, level) in [
        ("DubSub", -3.3258),
        ("DubCenter", -2.9686),
        ("FathomFive", -5.3574),
    ] {
        let mut controls = vec![0.32; find(name).params.len()];
        *controls.last_mut().unwrap() = 1.;
        check_response(name, &controls, level, 0.02);
    }
}

#[test]
fn tape_head_and_rolloff_are_tuned_to_the_same_clock() {
    check_response("ToTape5", &rate_controls("ToTape5"), 9.629, 0.012);
    check_response("ToTape6", &rate_controls("ToTape6"), 13.450, 0.012);
}

#[test]
fn bass_and_texture_keep_full_bandwidth_on_the_direct_signal() {
    for (name, controls) in [
        ("DubSub", &[0.; 10][..]),
        ("Deckwrecka", &[0.]),
        ("DubSub2", &[0.; 3]),
        ("OrbitKick", &[0.; 6]),
        ("OrbitKickMono", &[0.; 6]),
        ("Overheads", &[0.; 3]),
        ("Pop", &[0.; 3]),
        ("DubCenter", &[0.; 10]),
        ("BassKit", &[0.5; 4]),
        ("FathomFive", &[0.; 4]),
        ("Texturize", &[0.; 3]),
        ("TexturizeMS", &[0.; 6]),
        ("DarkNoise", &[0.; 4]),
        ("ToTape5", &[0.; 6]),
        ("ToTape6", &[0.; 6]),
    ] {
        let mut fx = load(find(name));
        for rate in [44100usize, 48000, 95999, 192000] {
            for render in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let mut l = [0.; 512];
                let mut r = l;
                l[15] = 0.75;
                r[124] = -0.5;
                let lag = if name == "DarkNoise" || rate == 44100 {
                    0
                } else {
                    2 * (24 * rate).div_ceil(44100usize) - usize::from(name != "Overheads")
                };
                for (a, b) in l.chunks_mut(33).zip(r.chunks_mut(33)) {
                    render(&mut fx, rate as f64, controls, a, b);
                }
                assert_eq!(fx.latency() as usize, lag, "{name} at {rate}");
                for (ch, k, gain) in [(&l, 15, 0.75), (&r, 124, -0.5)] {
                    for (i, x) in ch.iter().enumerate() {
                        let want = if i == k + lag { gain } else { 0. };
                        assert!((x - want).abs() < 1e-6, "{name} at {rate}, {i}: {x}");
                    }
                }
            }
        }
    }
}

#[test]
fn variable_speed_detectors_preserve_their_working_levels() {
    for (name, db, tolerance) in [
        ("Pressure4", 2.1837, 0.05),
        ("Pressure4Mono", 2.1257, 0.11),
        ("Pressure5", 10.4103, 0.14),
        ("VariMu", 2.2471, 0.15),
        ("Pop", -2.0087, 0.015),
        ("Pop2", 3.2698, 0.08),
        ("Thunder", 0.7834, 0.28),
        ("PurestSquish", 1.908, 0.80),
        ("BlockParty", 6.8613, 0.56),
        ("Overheads", -12.4101, 0.09),
    ] {
        check_response(name, &rate_controls(name), db, tolerance);
    }
}

#[test]
fn sparse_filters_and_alignment_offsets_keep_their_physical_ages() {
    for (name, gain, limit) in [
        ("PrimeFIR", -8.782, 0.21),
        ("Silken", 1.175, 0.06),
        ("SampleUndelay", -2.510, 0.02),
        ("Golem", -2.725, 0.008),
    ] {
        check_response(name, &rate_controls(name), gain, limit);
    }
}

#[test]
fn console_strips_and_tape_keep_their_design_levels() {
    for (name, gain, tolerance) in [
        ("ConsoleR", 15.835435, 0.07),
        ("ConsoleRMono", 19.170182, 0.07),
        ("MidBump", 9.115357, 0.002),
        ("ConsoleHBuss", -25.044003, 0.004),
        ("ConsoleHChannel", 3.433694, 0.004),
        ("ConsoleHPre", 6.056652, 0.004),
        ("ConsoleX2Buss", 2.105533, 0.004),
        ("ConsoleX2Channel", 8.290418, 0.004),
        ("ConsoleX2Pre", 11.317172, 0.004),
        ("ConsoleXBuss", -92.823654, 0.008),
        ("ConsoleXChannel", -4.956609, 0.004),
        ("ConsoleXPre", -4.722856, 0.004),
        ("ConsoleX3", 0.076653, 0.02),
        ("ConsoleX3Mono", 4.372337, 0.02),
    ] {
        check_response(name, &rate_controls(name), gain, tolerance);
    }
}

#[test]
fn console_latency_switches_with_the_ultrasonic_section() {
    // The last unfiltered integer rate is 49 kHz for Console8 and
    // floor(30000 / 0.49999) for PurestConsole2. The two output limiters
    // need one further frame on either side of the change.
    for (name, last, limiter) in [
        ("Console8ChannelIn", 49_000, 0),
        ("Console8ChannelOut", 49_000, 0),
        ("Console8ChannelHype", 49_000, 0),
        ("Console8SubIn", 49_000, 0),
        ("Console8SubOut", 49_000, 0),
        ("Console8SubHype", 49_000, 0),
        ("Console8BussIn", 49_000, 0),
        ("Console8BussOut", 49_000, 1),
        ("Console8BussHype", 49_000, 0),
        ("Console8LiteChannel", 49_000, 0),
        ("Console8LiteBuss", 49_000, 1),
        ("PurestConsole2Channel", 60_001, 0),
        ("PurestConsole2Buss", 60_001, 0),
    ] {
        let d = find(name);
        let mut fx = load(d);
        let controls = rate_controls(name);
        for (rate, delay) in [(last, limiter), (last + 1, 47 + limiter)] {
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                let mut left = [0.; 128];
                let mut right = left;
                left[16] = 0.125;
                right[16] = -0.125;
                process(&mut fx, f64::from(rate), &controls, &mut left, &mut right);
                assert_eq!(fx.latency(), delay, "{name} at {rate}");
                assert_eq!(d.latency_at(f64::from(rate)), delay);
                for channel in [left, right] {
                    let center = 16 + delay as usize;
                    if rate == last {
                        // Hype peaks two samples later, but its first
                        // curvature term responds to the input immediately.
                        let first = channel.iter().position(|x| x.abs() > 1e-3);
                        assert_eq!(first, Some(center), "{name} at {rate}");
                    } else {
                        // The 96 kHz round trip adds 47 frames. Allow
                        // another three for the filter and curvature peak.
                        let peak = channel
                            .iter()
                            .enumerate()
                            .max_by(|(_, a), (_, b)| a.abs().total_cmp(&b.abs()))
                            .unwrap()
                            .0;
                        assert!(
                            (center..=center + 3).contains(&peak),
                            "{name} at {rate}, peak {peak}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn distributed_console_stages_retain_their_reference_levels() {
    // CD and DAT rates run without the ultrasonic section. At higher
    // rates the filtered stages retain their 96 kHz calibration.
    for (name, cd, dat, high) in [
        ("Console8BussHype", 0.952148, 0.497620, 0.116896),
        ("Console8BussIn", 0.072945, 0.074859, -0.168445),
        ("Console8BussOut", 5.253174, 5.253174, 5.025574),
        ("Console8ChannelHype", 0.893783, 0.444177, 0.494602),
        ("Console8ChannelIn", 0.023755, 0.025646, 0.067613),
        ("Console8ChannelOut", 5.096375, 5.096373, 5.417704),
        ("Console8LiteBuss", 5.323593, 5.325469, 4.936501),
        ("Console8LiteChannel", 5.118841, 5.120628, 5.478975),
        ("Console8SubHype", 0.952148, 0.497620, 0.314316),
        ("Console8SubIn", 0.072945, 0.074859, -0.037021),
        ("Console8SubOut", 5.096375, 5.096373, 5.292100),
        ("PurestConsole2Buss", 0.048920, 0.048921, 0.163049),
        ("PurestConsole2Channel", -0.047829, -0.047829, -0.090917),
    ] {
        check_rate_response(
            name,
            &rate_controls(name),
            [cd, dat, high, high, high, high],
            0.003,
        );
    }
    for (name, gain, tolerance) in [
        ("Console7Buss", -3.623766, 0.003),
        ("Console7Cascade", 10.660329, 0.007),
        ("Console7Channel", -2.044049, 0.003),
        ("Console7Crunch", 10.815243, 0.007),
        ("Hype", 0.420925, 0.05),
    ] {
        check_response(name, &rate_controls(name), gain, tolerance);
    }
}

#[test]
fn nikola_retriggers_a_fixed_468_sample_discharge_at_every_rate() {
    let mut fx = load(find("Nikola"));
    for rate in RATES {
        for process in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            let mut left = [0.5; 1024];
            left[0] = -0.5;
            left[511] = -0.5;
            let mut right = left;
            for (l, r) in left.chunks_mut(131).zip(right.chunks_mut(131)) {
                process(&mut fx, rate as f64, &[1., 1.], l, r);
            }
            assert_eq!(fx.latency(), 0);
            for trigger in [1, 512] {
                for (i, value) in [
                    (0, 0.5),
                    (1, 0.04339791654),
                    (468, -0.00128189661),
                    (469, 0.5),
                ] {
                    assert!(
                        (left[trigger + i] - 0.5 * value).abs() < 1e-7,
                        "{rate} Hz, offset {i}"
                    );
                }
            }
        }
    }
}

#[test]
fn distortion_adds_averages_on_both_sides_of_the_curve() {
    let mut fx = load(find("Distortion"));
    // Density on the first frame is a sine between two cascades.
    // Every active two-sample average halves its own initial input.
    for (start, end, before, after) in [
        (44_100., 49_999., 1, 0),
        (50_000., 74_999., 2, 0),
        (75_000., 99_999., 3, 0),
        (100_000., 124_999., 4, 1),
        (125_000., 149_999., 5, 1),
        (150_000., 174_999., 6, 2),
        (175_000., 192_000., 7, 2),
    ] {
        for rate in [start, end] {
            for process in [Vst3::process, Vst3::process_f32] {
                for wet in [0., 0.375, 1.] {
                    fx.reset();
                    let (mut l, mut r) = ([0.75], [-0.625]);
                    process(&mut fx, rate, &[0.5, 0., 0.5, wet], &mut l, &mut r);
                    assert_eq!(fx.latency(), 0);
                    for (x, y) in [(0.75_f64, l[0]), (-0.625, r[0])] {
                        let shaped = (x / 2_f64.powi(before)).sin() / 2_f64.powi(after);
                        let expected = x + (shaped - x) * f64::from(wet);
                        assert!((y - expected).abs() < 1e-7, "{rate} Hz, wet {wet}: {y}");
                    }
                }
            }
        }
    }
    // The same five tones at each rate through Spiral, using the
    // corresponding binomial impulse responses before and after it.
    check_rate_response(
        "Distortion",
        &rate_controls("Distortion"),
        [8.038228, 8.120207, 8.188983, 8.249643, 8.290189, 8.337658],
        0.003,
    );
}

#[test]
fn speaker_filters_averages_and_high_band_stages_keep_their_gain() {
    for (name, gain, tolerance) in [
        ("Cabs2", -3.369644, 0.003),
        ("Hull", -0.298246, 0.003),
        ("HypersonX", -0.013914, 0.003),
        ("Hypersonic", 0.000000, 0.003),
        ("PurestWarm2", -0.050878, 0.003),
        ("Shape", 0.156172, 0.003),
        ("SlewSonic", 2.238434, 0.003),
        ("Tube", 4.371940, 0.003),
        ("Tube2", 4.045796, 0.003),
        ("UltrasonX", -0.038900, 0.003),
        ("Ultrasonic", -0.000001, 0.003),
        ("UltrasonicLite", -0.018010, 0.003),
        ("UltrasonicMed", -0.047646, 0.003),
    ] {
        check_response(name, &rate_controls(name), gain, tolerance);
    }
}

#[test]
fn ultrasonic_sections_keep_the_same_treble_and_stop_band() {
    for (name, cd, dat, high) in [
        ("PurestConsole2Channel", -0.00068, -0.00068, -0.40006),
        ("Console8ChannelHype", 8.27437, 7.24075, 7.23544),
    ] {
        let p: Vec<_> = find(name).params.iter().map(|p| p.default).collect();
        for (rate, expected) in RATES.into_iter().zip([cd, dat, high, high, high, high]) {
            for single in [false, true] {
                let db = sine_gain(name, &p, rate, 15070., single);
                assert!((db - expected).abs() < 0.01, "{name} at {rate} Hz: {db}");
            }
        }
    }
    // The named 20 and 25 kHz filters are ten- and fourteen-pole
    // Butterworth cascades, both down 3.01 dB at the design corner.
    for (name, cutoff) in [("Ultrasonic", 20000.), ("Hypersonic", 25000.)] {
        for rate in [88200, 96000, 176400, 192000] {
            for single in [false, true] {
                let at = sine_gain(name, &[], rate, cutoff, single);
                assert!((at + 3.0103).abs() < 0.01, "{name} at {rate} Hz: {at}");
                let above = sine_gain(name, &[], rate, cutoff * 1.5, single);
                assert!(above < -45., "{name} at {rate} Hz: {above}");
            }
        }
    }
    for (name, expected) in [
        ("UltrasonicLite", -0.34806),
        ("UltrasonicMed", -0.92118),
        ("UltrasonX", -0.73332),
        ("HypersonX", -0.27027),
    ] {
        let p: Vec<_> = find(name).params.iter().map(|p| p.default).collect();
        for rate in RATES {
            for single in [false, true] {
                let db = sine_gain(name, &p, rate, 15070., single);
                assert!((db - expected).abs() < 0.01, "{name} at {rate} Hz: {db}");
            }
        }
    }
}
