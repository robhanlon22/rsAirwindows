use super::{Offline, check_formats, check_rates};

#[test]
fn pitch_delay_needs_an_input_to_start_regenerating() {
    check_formats("PitchDelay", |host| {
        for (initial, regen, pulse_level) in
            [(1., 1., 0.), (0.9, 0.9, 0.), (0., 1., 0.), (1., 1., 1e-6)]
        {
            host.reset();
            let mut peak = 0_f64;
            let seconds = 7;
            let mut elapsed = 0;
            let rate = host.rate as usize;
            while elapsed < rate * seconds {
                let n = 1024.min(rate - elapsed % rate);
                let mut l = [0.; 1024];
                let mut r = l;
                if elapsed == 0 {
                    l[..16].fill(pulse_level);
                }
                let feedback = if elapsed < rate { initial } else { regen };
                host.render(&[1., feedback, 0.5, 0., 0.5, 1.], &mut l[..n], &mut r[..n]);
                assert!(r[..n].iter().all(|s| s.abs() < 1e-7));
                for x in &l[..n] {
                    peak = peak.max(x.abs());
                }
                elapsed += n;
            }
            if pulse_level == 0. {
                assert!(peak < 1e-7, "silence grew to {peak}");
            } else {
                assert!(
                    peak > 0.1,
                    "real input did not regenerate at {} Hz",
                    host.rate
                );
            }
        }
    });
}

#[test]
fn shortening_bright_ambience2_cannot_amplify_the_previous_cluster() {
    check_formats("BrightAmbience2", |host| {
        for impulse_amplitude in [0., 1e-6] {
            for (step, length, blocks) in [(1, 0.185, 4096), (16, 0.3, 4096)] {
                host.reset();
                let mut peak = 0_f64;
                for i in 0..blocks {
                    let mut l = [0.; 16];
                    let mut r = l;
                    if i == 0 {
                        // Give the room the same impulse area at both rates.
                        l[0] = impulse_amplitude * host.rate / 44100.;
                    }
                    let size = if i == 0 || i % 2 == 1 { length } else { 0. };
                    let feedback = if i == 0 { 0. } else { 1. };
                    host.render(&[0., size, feedback, 1.], &mut l[..step], &mut r[..step]);
                    for x in l.into_iter().chain(r) {
                        peak = peak.max(x.abs());
                    }
                }
                if impulse_amplitude == 0. {
                    if host.single {
                        assert!(
                            peak < 1e-7,
                            "silence exceeded dither at {peak} with {step}-frame edits"
                        );
                    } else {
                        assert_eq!(peak, 0.);
                    }
                } else {
                    assert!(
                        (1e-7..1e-5).contains(&peak),
                        "impulse reached {peak} with {step}-frame edits"
                    );
                }
            }
        }
        shortening_a_cluster_preserves_the_polarity_of_the_first_echo(host);
    });
}

#[test]
fn bright_ambience3_only_builds_a_drone_from_audio() {
    check_formats("BrightAmbience3", |host| {
        if host.rate == 192_000. {
            check_closed_feedback(host, 0.03125, 0.03125, 0.185);
            return;
        }
        for (initial, impulse_amplitude) in [(1., 0.), (0., 0.), (1., 1e-6)] {
            host.reset();
            let mut peak = 0_f64;
            // Longer than ten seconds at 44.1 kHz.
            for block in 0..436 {
                let mut l = [0.; 1024];
                let mut r = l;
                if block == 0 {
                    l[0] = impulse_amplitude;
                }
                let feedback = if block < 43 { initial } else { 1. };
                host.render(&[0.006, 0.326, feedback, 1.], &mut l, &mut r);
                for x in l.into_iter().chain(r) {
                    peak = peak.max(x.abs());
                }
            }
            if impulse_amplitude == 0. {
                assert!(peak < 1e-7, "silence grew to {peak}");
            } else {
                assert!(peak > 1., "the drone did not develop, peak {peak}");
            }
        }
        for start in [0.006, 1.] {
            check_closed_feedback(host, start, 0.006, 0.326);
        }
    });
}

#[test]
fn mv_keeps_live_feedback_and_retires_bypassed_delays() {
    for name in ["MV", "MV2"] {
        check_rates(name, &[44_100., 192_000.], |host| {
            check_mv_bypass(host);
            for pulse_level in [0., 0.125] {
                host.reset();
                for block in 0..65 {
                    let mut l = [0.; 1024];
                    let mut r = l;
                    if block == 0 {
                        l[..4].fill(pulse_level);
                    }
                    let regen = if block == 64 { 0. } else { 1. };
                    host.render(&[0., 0.5, regen, 1., 1.], &mut l, &mut r);
                    assert!(r.iter().all(|s| s.abs() < 1e-7));
                    if pulse_level == 0. {
                        assert!(l.iter().all(|s| s.abs() < 1e-7));
                    } else if block == 63 {
                        assert!(l.iter().all(|s| s.abs() > 1e-3));
                    } else if block == 64 {
                        assert!(l[1023].abs() < 1e-7);
                    }
                }
            }
        });
    }
}

fn check_mv_bypass(host: &mut Offline<'_>) {
    let enabled = [0.04, 1., 0., 1., 1.];
    let bypass = [0., 1., 0., 1., 1.];
    let rate = host.rate as usize;
    // A control at the frame immediately preceding a design tick
    // governs that tick. Rounding up can add a whole tick to a gap.
    let clock = if host.desc.name == "MV" { rate } else { 44_100 };
    let frames = |ticks: usize| ticks * rate / clock;
    let scale = host.rate / clock as f64;
    // A partially audible line still writes during its 2 ms fade.
    let fade = clock / 500;
    // Evaluate the continuous Blackman-windowed sinc independently of
    // the converter's lookup tables. A single impulse centered at tick
    // zero is orthogonal to every other integer design tick. Normalize
    // its host amplitude to produce 0.5 at the input of the allpass.
    let kernel = |t: f64| {
        let x = std::f64::consts::PI * t;
        if t == 0. {
            1.
        } else if t.abs() >= 24. {
            0.
        } else {
            x.sin() / x * (0.42 + 0.5 * (x / 24.).cos() + 0.08 * (x / 12.).cos())
        }
    };
    let norm = (-105..=105)
        .map(|i| kernel(f64::from(i) / scale))
        .sum::<f64>();
    let excite = |host: &mut Offline<'_>, params: &[f32; 5]| {
        let mut pulse = [0.; 5];
        pulse[0] = norm * 0.5;
        host.render(params, &mut pulse[..frames(1)], &mut [0.; 5][..frames(1)]);
    };
    for gap in [2047, 2048] {
        host.reset();
        excite(host, &enabled);
        mv_peak(host, &bypass, frames(1 + fade + gap) - frames(1));
        let (peak, index) = mv_peak_at(host, &enabled, frames(4096));
        let frame = frames(1 + fade + gap) + index;
        if gap == 2047 {
            // The first stage returns (1-g²) sin(input), g=1/2, at
            // 2088 active ticks. Only the return filter has a fractional
            // phase. Check its height and the exact compensated frame.
            let arrival = (2088 + gap) as f64 * scale;
            let phase = (arrival.round() - arrival) / scale;
            let weight = kernel(phase)
                / (-24..=24)
                    .map(|i| kernel(phase + f64::from(i)))
                    .sum::<f64>();
            let expected = (0.75 * 0.5_f64.sin()).asin() * weight;
            assert_eq!(
                frame,
                arrival.round() as usize + host.desc.latency_at(host.rate) as usize
            );
            assert!(
                (peak - expected).abs() < 1e-6,
                "{gap} ticks, peak {peak:?}, expected {expected}"
            );
        } else {
            assert!(peak < 1e-7, "{gap} ticks, peak {peak:?}");
        }
    }

    let mut sparse_return = |lead, count| {
        host.reset();
        mv_peak(host, &bypass, frames(lead));
        excite(host, &enabled);
        for i in 0..count {
            let start = 1 + i * 128;
            mv_peak(host, &bypass, frames(start + 127) - frames(start));
            mv_peak(host, &enabled, frames(start + 128) - frames(start + 127));
        }
        mv_peak(host, &enabled, frames(4096))
    };
    let peak = sparse_return(0, 64);
    assert!(peak < 1e-7, "sparse updates, peak {peak}");
    let immediate = sparse_return(0, 25);
    // An exact number of host frames at both rates.
    let after_silence = sparse_return(7 * 147, 25);
    assert!(
        immediate > 0.35 && (immediate - after_silence).abs() < 1e-6,
        "first-use peaks {immediate} and {after_silence}"
    );

    // The analysis pre-ring of a wide pulse can reach an earlier
    // Depth setting while the host input was still silent. Opening
    // the stage on the first live frame must use that frame's Depth.
    let mut live = |previous: &[f32; 5]| {
        host.reset();
        mv_peak(host, previous, frames(147) + 1);
        let mut pulse = [0.25; 5];
        let n = frames(1);
        host.render(&enabled, &mut pulse[..n], &mut [0.; 5][..n]);
        mv_peak(host, &bypass, frames(128) - n);
        mv_peak(host, &enabled, frames(4096))
    };
    let armed = live(&enabled);
    let later = live(&bypass);
    assert!(
        armed > 0.1 && (armed - later).abs() < 1e-6,
        "early Depth {armed}, at onset {later}"
    );

    let dark = [0.08, 0., 0., 1., 1.];
    host.reset();
    excite(host, &dark);
    mv_peak(host, &[0.08, 1., 0., 1., 1.], frames(131072));
    let peak = mv_peak(host, &dark, frames(4096));
    assert!(peak < 1e-7, "damping returned {peak}");
}

fn mv_peak(host: &mut Offline<'_>, params: &[f32; 5], frames: usize) -> f64 {
    mv_peak_at(host, params, frames).0
}

fn mv_peak_at(host: &mut Offline<'_>, params: &[f32; 5], frames: usize) -> (f64, usize) {
    let mut peak = (0_f64, 0);
    for start in (0..frames).step_by(1024) {
        let n = (frames - start).min(1024);
        let mut left = [0.; 1024];
        let mut right = left;
        host.render(params, &mut left[..n], &mut right[..n]);
        assert!(right[..n].iter().all(|x| x.abs() < 1e-7));
        for (i, x) in left[..n].iter().enumerate() {
            if x.abs() > peak.0 {
                peak = (x.abs(), start + i);
            }
        }
    }
    peak
}

#[test]
fn console5_releases_the_offset_after_an_overload() {
    for name in ["Console5Channel", "Console5DarkCh", "Console5Buss"] {
        check_formats(name, |host| {
            for (overload, floor) in [(4., 0.), (-4., 1. / 1073741824.), (f64::from(f32::MAX), 0.)]
            {
                host.reset();
                for block in 0..96 {
                    let mut l = [floor; 1024];
                    if block < 32 {
                        if overload > 4. {
                            if block == 31 {
                                l[1023] = overload;
                            }
                        } else {
                            l.fill(overload);
                        }
                    }
                    let mut r = l.map(|x| -x);
                    host.render(&[1.], &mut l, &mut r);
                    if block == 95 {
                        let peak = l.into_iter().chain(r).map(f64::abs).fold(0., f64::max);
                        assert!(peak < 1e-6, "{name} retained {peak} after {overload}");
                    }
                }
            }
        });
    }
}

#[test]
fn echojam_needs_a_source_for_a_sustained_return() {
    // At full Speed the tank advances on frames 0, 2, 4, ... at either rate.
    // Pattern 1's shortest left path is A–E–I–M and its longest is D–H–L–O.
    // The quadratic return of each tank impulse spans offsets 1 through 5.
    const FIRST: usize = 2 * (17 + 19 + 47 + 67) + 1;
    const LAST: usize = 2 * (29 + 6361 + 61 + 6257) + 5;
    const LAST_BLOCK: usize = LAST / 1024;

    check_formats("Echojam", |host| {
        let full = (64. * host.rate / 44100.).ceil() as usize;
        // Reopening at the start of the final block leaves time for the
        // feedback ramp to catch the last taps. One block later it cannot.
        for (amplitude, pause, live) in [
            (0., 0, false),
            (0.25, 0, true),
            (0.25, LAST_BLOCK, true),
            (0.25, LAST_BLOCK + 1, false),
            (0., 64, false),
            (0.25, 64, false),
            (0.25, full, false),
        ] {
            host.reset();
            let mut peak = 0_f64;
            let mut first = None;
            let mut last = None;
            let end = 128.max(pause + 64);
            for block in 0..end {
                let mut l = [0.; 1024];
                let mut r = l;
                if block == 0 {
                    l[0] = amplitude;
                }
                let regen = if block < pause { 0. } else { 1. };
                host.render(&[0., regen, 1., 1.], &mut l, &mut r);
                for (i, (x, y)) in l.into_iter().zip(r).enumerate() {
                    let level = x.abs().max(y.abs());
                    if level > 1e-6 {
                        let frame = block * 1024 + i;
                        first.get_or_insert(frame);
                        last = Some(frame);
                    }
                    if amplitude == 0. || block >= end - 8 {
                        peak = peak.max(level);
                    }
                }
            }
            assert_eq!(first, (amplitude != 0.).then_some(FIRST));
            if live {
                assert!(peak > 1e-5, "{} Hz, pause {pause}, peak {peak}", host.rate);
            } else {
                assert!(peak < 1e-7, "{} Hz, pause {pause}, peak {peak}", host.rate);
                assert_eq!(last, (amplitude != 0.).then_some(LAST));
            }
        }
    });
}

fn shortening_a_cluster_preserves_the_polarity_of_the_first_echo(host: &mut Offline<'_>) {
    for input_level in [0.75, 0.875, -0.875, 1.25] {
        host.reset();
        // The first left tap arrives on tick six. Use a single pulse with
        // the same angle as the sum of 17 equal contributions, so we can
        // observe the first return with the feedback already fully open.
        let stride = host.rate / 44100.;
        let lag = f64::from(host.desc.latency_at(host.rate));
        let edit = (6. * stride).floor() as usize;
        let mut left = vec![0.; (lag + 15. * stride).ceil() as usize + 8];
        let mut right = vec![0.; left.len()];
        // An impulse on the first sampling instant excites exactly one
        // design tick. Read its actual angle to include the DC normalization
        // of the input filter before taking the sine.
        left[0] = input_level * 17. * stride;
        host.render(&[0., 0.185, 1., 1.], &mut left[..edit], &mut right[..edit]);
        host.render(&[0., 0., 1., 1.], &mut left[edit..], &mut right[edit..]);
        let at = |output: &[f64], tick: f64| {
            let t = lag + tick * stride;
            if t.fract() == 0. {
                return output[t as usize];
            }
            // Reconstruct the fractional 192 kHz position, rather than
            // measuring an adjacent host sample on the skirt of the pulse.
            let start = t as usize - 7;
            let at = t - start as f64;
            (0..16)
                .map(|i| {
                    let w = (0..16)
                        .filter(|&j| j != i)
                        .map(|j| (at - j as f64) / (i as f64 - j as f64))
                        .product::<f64>();
                    output[start + i] * w
                })
                .sum()
        };
        let angle = at(&left, 5.);
        assert!((angle - input_level * 17_f64.sqrt()).abs() < 1e-4);
        let mix = 8. * 500. / 44100.;
        let echo = angle.sin() / 18_f64.sqrt();
        let expected = echo * ((1. - mix) / 17_f64.sqrt() + mix);
        let actual = at(&right, 13.);
        assert!(
            (actual - expected).abs() < 1e-7,
            "{input_level} at {} Hz produced {actual} vs {expected}",
            host.rate
        );
    }
}

fn check_closed_feedback(host: &mut Offline<'_>, start: f32, next: f32, length: f32) {
    host.reset();
    for (position, regen, frames) in [(start, 0., host.rate as usize), (next, 1., 20_000)] {
        let mut done = 0;
        while done < frames {
            let count = (frames - done).min(1024);
            let mut l = [0.; 1024];
            let mut r = l;
            if regen == 0. && done == 0 {
                l[..4].fill(0.25);
            }
            host.render(
                &[position, length, regen, 1.],
                &mut l[..count],
                &mut r[..count],
            );
            if regen == 1. {
                let peak = l.into_iter().chain(r).map(f64::abs).fold(0., f64::max);
                if host.single {
                    assert!(peak < 1e-7);
                } else {
                    assert_eq!(peak, 0.);
                }
            }
            done += count;
        }
    }
}

#[test]
fn short_buss_tracks_both_polarities_and_releases_at_center() {
    check_formats("ShortBuss", |host| {
        let mut peak = 0.0_f64;
        let rate = host.rate as usize;
        for start in (0..rate).step_by(1024) {
            let count = (rate - start).min(1024);
            let mut left: [f64; 1024] = std::array::from_fn(|i| {
                0.9 * ((start + i) as f64 * std::f64::consts::TAU * 220. / host.rate).sin()
            });
            let mut right = left.map(|x| -x);
            host.render(&[1.; 2], &mut left[..count], &mut right[..count]);
            for i in 0..count {
                peak = peak.max(left[i].abs()).max(right[i].abs());
            }
        }
        assert!((1.3..1.4).contains(&peak), "{} Hz peak {peak}", host.rate);
        for control in [0.5, 0.501] {
            for _ in 0..64 {
                host.render(&[control, 1.], &mut [0.; 1024], &mut [0.; 1024]);
            }
            let mut left = [0.25];
            let mut right = left;
            host.render(&[control, 1.], &mut left, &mut right);
            for value in [left[0], right[0]] {
                assert!((value - 0.25).abs() < 1e-6, "centered response {value}");
            }
            host.render(&[1.; 2], &mut [0.9; 1024], &mut [-0.9; 1024]);
        }
        // Even widely spaced peaks can drive reverse feedback.
        host.reset();
        for cycle in 0..64 {
            let x = if cycle % 2 == 0 { 34. } else { -34. };
            let mut left = [0.; 1024];
            left[0] = x;
            host.render(&[0., 1.], &mut left, &mut [0.; 1024]);
            assert!(
                (0.0..=2.000_001).contains(&(left[0] / x)),
                "cycle {cycle}, input {x}, output {}",
                left[0]
            );
            host.render(&[0., 1.], &mut [0.; 1024], &mut [0.; 1024]);
        }
    });
}
