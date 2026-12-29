use super::{Offline, check_formats};

#[test]
fn moving_crossovers_decay_after_the_source_stops() {
    for name in ["SmoothEQ", "SmoothEQ2"] {
        check_formats(name, |host| {
            check_crossover_tail(host, None);
            if name == "SmoothEQ2" {
                for low in [0., 0.015] {
                    host.reset();
                    check_crossover_tail(host, Some(low));
                }
            }
        });
    }
}

fn check_crossover_tail(host: &mut Offline<'_>, close_to: Option<f32>) {
    let name = host.desc.name;
    let rate = host.rate;
    let mut pos = 0;
    for block in 0..128 {
        let (controls, frames) = if let Some(low) = close_to {
            // Boost Bass and close both low frequency controls as the input stops.
            let low = if block < 16 { 0.5 } else { low };
            ([0.5, 0.5, 0.5, 1., 0.5, 0.5, low, low], 1024)
        } else {
            // Keep moving the cutoffs throughout the silent tail.
            let controls = std::array::from_fn(|i| ((block + i) % 2) as f32);
            let frames = if block < 32 {
                [1, 2, 5, 17, 127, 1024, 256, 512][block % 8]
            } else {
                1024
            };
            (controls, frames)
        };
        let params = &controls[..host.desc.params.len()];
        let mut left = [0.; 1024];
        let mut right = left;
        if block < 16 {
            for i in 0..frames {
                left[i] = if close_to.is_some() || pos % 97 < 48 {
                    0.125
                } else {
                    -0.125
                };
                right[i] = if pos % 21 < 13 { -left[i] } else { left[i] };
                pos += 1;
            }
        }

        host.render(params, &mut left[..frames], &mut right[..frames]);
        let limit = if block >= 96 { 1e-5 } else { 10. };
        assert!(
            left[..frames]
                .iter()
                .chain(&right[..frames])
                .all(|x| x.abs() < limit),
            "{name} at {rate}, close to {close_to:?}, block {block}"
        );
    }
}

#[test]
fn aura_retunes_without_exciting_its_feedback() {
    check_formats("Aura", |host| {
        for wet in [0., 0.01] {
            host.reset();
            host.render(&[1., 1.], &mut [0.25], &mut [-0.25]);
            let floor = 2.0_f64.powi(-30);
            for block in 0..64 {
                let mut left = [floor; 1024];
                let mut right = [0.; 1024];
                if block % 2 == 1 {
                    right[1023] = -floor;
                }
                host.render(&[1., wet], &mut left, &mut right);
                if block == 63 {
                    assert!(
                        left.iter().chain(&right).all(|x| x.abs() < 1e-5),
                        "ring at wet {wet}"
                    );
                }
            }
            let mut left = [floor; 1024];
            let mut right = [-floor; 1024];
            host.render(&[1., 1.], &mut left, &mut right);
            assert!(
                left.iter().chain(&right).all(|x| x.abs() < 1e-5),
                "ring on return from wet {wet}"
            );
        }
        for (a, b, n, m) in [
            ([1., 1.], [0.5, 1.], 4, 3),
            ([1., 1.], [1., 0.], 5, 57),
            ([1., 0.], [0.8, 0.], 50, 5),
        ] {
            host.reset();
            assert_eq!(host.desc.latency_at(host.rate), 0);
            let pulse = (host.rate / 44100.).round() as usize;
            let mut render = |params: [f32; 2], frames: usize, impulse: f64| {
                let mut l = [0.; 1024];
                let mut r = l;
                l[..pulse].fill(impulse);
                r[..pulse].fill(-impulse);
                host.render(&params, &mut l[..frames], &mut r[..frames]);
                l[..frames]
                    .iter()
                    .chain(&r[..frames])
                    .map(|x| x.abs())
                    .fold(0., f64::max)
            };
            for _ in 0..256 {
                assert!(render(a, n, 0.) < 1e-5, "{a:?} for {n} frames");
                assert!(render(b, m, 0.) < 1e-5, "{b:?} for {m} frames");
            }
            // Fresh full-Voicing step response from the upstream ten-tap
            // filter. Four consecutive host samples reach 0.1451 at 192 kHz.
            let expected = [0.025, 0.0543617711, 0.0984738431, 0.1451001373][pulse - 1];
            let peak = render([1., 1.], pulse, 0.25);
            assert!((peak - expected).abs() < 1e-7, "{a:?}/{b:?}: {peak}");
            for _ in 0..64 {
                render([1., 0.], 1024, 0.);
            }
            assert!(render([1., 1.], 1024, 0.) < 1e-5);
        }
    });
}

#[test]
fn biquad2_sweeps_cannot_excite_resonance_from_silence() {
    super::check_formats("Biquad2", |host| {
        for (from, to) in [(1., 0.625), (0.625, 1.)] {
            host.reset();
            for block in 0..160 {
                let mut r = [0.; 1000];
                if block == 159 {
                    r[999] = 0.125;
                }
                host.render(&[from, 0., 1., 1., 1.], &mut [0.; 1000], &mut r);
            }
            for _ in 0..8 {
                let mut r = [0.; 1024];
                let mut l = r;
                host.render(&[to, 0., 1., 1., 1.], &mut l, &mut r);
                assert!(l.iter().all(|x| x.abs() < 1e-6));
                assert!(r.iter().all(|x| x.abs() < 0.025));
            }
        }
        if host.rate != 44_100. {
            return;
        }
        for mode in [0., 0.3, 0.6, 1.] {
            host.reset();
            for cycle in 0..2048 {
                for (length, cutoff) in [(7, 1.), (137, 0.)] {
                    let mut l = [0.; 137];
                    let mut r = l;
                    if cycle == 0 && length == 7 {
                        l[0] = 0.125;
                    }
                    host.render(
                        &[mode, cutoff, 1., 1., 1.],
                        &mut l[..length],
                        &mut r[..length],
                    );
                    assert!(r[..length].iter().all(|x| x.abs() < 1e-6));
                    if cycle > 1024 {
                        assert!(l[..length].iter().all(|x| x.abs() < 1e-6));
                    }
                }
            }
        }
    });
}

#[test]
fn preponderant_preserves_channel_balance_on_identical_impulses_after_silence() {
    check_formats("Preponderant", |host| {
        for params in [[0.75, 0.25, 0.875, 0., 1.], [0.25, 0.5, 0.75, 0.5, 1.]] {
            // Use complete 10 ms intervals so the three probes excite
            // the same fractional position in the analysis window.
            let delay = host.desc.latency_at(host.rate) as usize;
            let width = (host.rate / 44_100.).round() as usize;
            let mut first = 0.;
            // A new converter has no preceding analysis taps. Check this
            // onset too, but compare pauses after the same pre-roll.
            for pause in [0, 1, 19, 300] {
                host.reset();
                let quiet = pause * (host.rate as usize / 100);
                for i in (0..quiet).step_by(1024) {
                    let n = (quiet - i).min(1024);
                    host.render(&params, &mut [0.; 1024][..n], &mut [0.; 1024][..n]);
                }
                let mut l = [0.; 256];
                l[..width].fill(0.125);
                let mut r = l;
                host.render(&params, &mut l, &mut r);
                if pause <= 1 {
                    first = l[delay];
                }
                assert!(
                    first > 0.01,
                    "Preponderant at {} Hz returned {first}",
                    host.rate
                );
                assert!(
                    l[delay] > 0.98 * first,
                    "{} Hz, {pause}, {first} vs {}",
                    host.rate,
                    l[delay]
                );
                assert!(l.into_iter().zip(r).all(|(a, b)| (a - b).abs() < 1e-6));
            }
        }
    });
}

#[test]
fn subtight_clears_stale_bass_on_the_quiet_channel_during_slope_changes() {
    check_formats("SubTight", |host| {
        let mut render = |silence_left: bool| {
            host.reset();
            let tone =
                |i: usize| 0.125 * ((i + 1) as f64 * std::f64::consts::TAU * 80. / host.rate).sin();
            let mut l = std::array::from_fn::<_, 256, _>(tone);
            let mut r = l;
            host.render(&[1., 0.5], &mut l, &mut r);
            let mut probes = Vec::new();
            for _ in 0..4 {
                host.render(
                    &[1., 0.49],
                    &mut [if silence_left { 0. } else { 0.125 }; 1024],
                    &mut [0.125; 1024],
                );
                let mut left = [0.];
                let mut right = [0.125];
                host.render(&[1., 0.5], &mut left, &mut right);
                probes.push((left[0], right[0]));
            }
            probes
        };
        let a = render(true);
        let b = render(false);
        for (&(_, right), &(_, other)) in a.iter().zip(&b) {
            assert_eq!(right, other);
        }
        assert!(a[1..].iter().all(|(left, _)| left.abs() < 1e-5), "{a:?}");
        if host.rate == 44100. {
            // This one-frame return now includes only the first step
            // of the rising path. Check the tap before attenuation.
            let contribution = a[0].0.abs() / (500. / host.rate);
            assert!((0.05..4.01).contains(&contribution), "{a:?}");
        }
    });
}

#[test]
fn acceleration2_bounds_peaks_and_decay_during_rapid_limit_changes() {
    super::check_rates("Acceleration2", &[44_100., 48_000., 192_000.], |host| {
        let mut peak = 0_f64;
        for cycle in 0..32 {
            let mut l = [1e-20; 3];
            if cycle == 0 {
                l[0] = 0.125;
            }
            if cycle == 31 {
                l[2] = 0.125;
            }
            let mut r = std::array::from_fn::<_, 3, _>(|i| {
                0.125 * (std::f64::consts::TAU * 1000. * (cycle * 3 + i) as f64 / host.rate).sin()
            });
            host.render(&[0., 1.], &mut l[..2], &mut r[..2]);
            host.render(&[1., 1.], &mut l[2..], &mut r[2..]);
            peak = l.into_iter().chain(r).map(f64::abs).fold(peak, f64::max);
        }
        let mut l = [1e-20; 1024];
        let mut r = l;
        host.render(&[1., 1.], &mut l, &mut r);
        peak = l.into_iter().chain(r).map(f64::abs).fold(peak, f64::max);
        assert!((0.05..0.2).contains(&peak), "{} Hz: peak {peak}", host.rate);
        assert!(l[1023].abs() < 1e-6 && r[1023].abs() < 1e-6);
    });
}

#[test]
fn a_one_frame_edit_leaves_the_other_phase_alone() {
    for name in [
        "BiquadOneHalf",
        "Baxandall",
        "Baxandall2",
        "Baxandall3",
        "DubPlate2",
    ] {
        super::check_formats(name, |host| {
            let mut a: Vec<_> = host.desc.params.iter().map(|p| p.default).collect();
            let mut b = a.clone();
            if name == "BiquadOneHalf" {
                a = vec![0., 0.75, 0.75, 1.];
                b = vec![0.625, 0.5, 1., 1.];
            } else {
                let treble = usize::from(matches!(name, "Baxandall3" | "DubPlate2"));
                b[treble] = 0.;
            }
            for lead in 0..2 {
                let [plain, edited] = [&a, &b].map(|middle| {
                    host.reset();
                    if lead == 1 {
                        host.render(&a, &mut [1e-20], &mut [-1e-20]);
                    }
                    host.render(&a, &mut [0.125], &mut [-0.125]);
                    host.render(middle, &mut [1e-20], &mut [-1e-20]);
                    let mut l = [1e-20; 32];
                    let mut r = [-1e-20; 32];
                    host.render(&a, &mut l, &mut r);
                    [l, r]
                });
                for (reference, after) in plain.into_iter().zip(edited) {
                    for i in (0..32).step_by(2) {
                        assert!(
                            (reference[i] - after[i]).abs() < 1e-7,
                            "{name} {lead} {i}: {} vs {}",
                            reference[i],
                            after[i]
                        );
                    }
                }
            }
        });
    }
}

#[test]
fn region_tuning_while_bypassed_cannot_erase_the_tail() {
    // First sample after reopening at 44.1 kHz. XRegion and ZRegion2
    // fade depth. ZRegion suspends four bands for one frame, then
    // restores their stored tuning with the downstream gain correction.
    for (name, level, reopened) in [
        ("XRegion", 0.5, 0.763889981),
        ("ZRegion", 0.1, 0.312032446),
        ("ZRegion2", 0.1, 0.761443403),
    ] {
        super::check_rates(name, &[44_100., 48_000., 96_000., 192_000.], |host| {
            let enabled = [level, 0.5, 0.25, 1., 1.];
            let [reference, edited] = [0.25, 0.75].map(|last| {
                host.reset();
                let mut l = std::array::from_fn::<_, 128, _>(|i| {
                    0.125 * (std::f64::consts::TAU * 1000. * i as f64 / host.rate).cos()
                });
                let mut r = l.map(|x| -x);
                host.render(&enabled, &mut l, &mut r);
                let mut l = [1e-20; 129];
                let mut r = [-1e-20; 129];
                host.render(&[level, 0.5, last, 0., 1.], &mut l[..1], &mut r[..1]);
                // Restore depth after exactly one frame at the zero setting.
                host.render(&enabled, &mut l[1..2], &mut r[1..2]);
                host.render(&enabled, &mut l[2..], &mut r[2..]);
                [l, r]
            });
            assert!(reference[0][1..].iter().any(|x| x.abs() > 0.05));
            assert_eq!(reference, edited, "{name} at {} Hz", host.rate);
            if host.rate == 44100. {
                for (channel, target) in reference.iter().zip([reopened, -reopened]) {
                    assert!((channel[1] - target).abs() < 2e-6, "{name}: {}", channel[1]);
                }
            }
            let [a, b] = [0.1875, 0.3125].map(|last| {
                host.reset();
                host.render(&[level, 0.25, last, 0., 1.], &mut [0.125], &mut [-0.125]);
                let mut l = [1e-20; 128];
                let mut r = [-1e-20; 128];
                let opened = [level, 0.25, 0.1875, 1., 1.];
                host.render(&opened, &mut l[..1], &mut r[..1]);
                host.render(&opened, &mut l[1..], &mut r[1..]);
                [l, r]
            });
            assert_eq!(a, b, "{name} first activation at {} Hz", host.rate);
        });
    }
}

#[test]
fn eq_only_refreshes_the_dormant_phases() {
    super::check_rates("EQ", &[44100.], strip_crossovers);
}

pub(super) fn strip_crossovers(host: &mut Offline<'_>) {
    let flat: Vec<_> = host.desc.params.iter().map(|p| p.default).collect();
    for (axis, level, every) in [(3, 0., 2), (6, 1., 2), (2, 1., 2), (2, 1., 3)] {
        let mut active = flat.clone();
        active[axis] = level;
        let render = |host: &mut Offline<'_>, prime: f64, input: f64, split: bool| {
            host.reset();
            host.render(&active, &mut [prime; 1024], &mut [-prime; 1024]);
            for _ in 0..8192 {
                for _ in 1..every {
                    host.render(&flat, &mut [input], &mut [-input]);
                }
                host.render(&active, &mut [input], &mut [-input]);
            }
            let mut l = [input; 64];
            let mut r = [-input; 64];
            let size = if split { 1 } else { l.len() };
            for (left, right) in l.chunks_mut(size).zip(r.chunks_mut(size)) {
                host.render(&active, left, right);
            }
            [l, r]
        };
        let quiet = render(host, 0.125, 1e-5, false);
        let reference = render(host, 1e-5, 1e-5, false);
        let control = host.desc.params[axis].name;
        for (x, y) in quiet
            .into_iter()
            .flatten()
            .zip(reference.into_iter().flatten())
        {
            assert!(
                (x - y).abs() < 1e-7,
                "{control} every {every} frames, {x} vs {y}"
            );
        }
        // A constant signal must not get a discontinuity from a cold restart.
        let steady = render(host, 0.125, 0.125, false);
        if control == "Bass" {
            let peak = steady[0]
                .windows(2)
                .map(|p| (p[0] - p[1]).abs())
                .fold(0., f64::max);
            // The last pulse starts a 2 ms level ramp, so compare
            // adjacent samples. The gain should rise by at least 0.09
            // here without a discontinuity in the constant input.
            assert!(
                peak < 0.0035 && steady[0][63] - steady[0][0] > 0.09,
                "{control} step {peak}"
            );
        } else {
            assert!(
                steady[0].iter().all(|x| (x - steady[0][0]).abs() < 1e-6),
                "{control}"
            );
        }
        assert_eq!(
            quiet,
            render(host, 0.125, 1e-5, true),
            "{control} block split"
        );
    }
}

pub(super) fn compressor_controls_the_eq_clock(host: &mut Offline<'_>) {
    let mut on: Vec<_> = host.desc.params.iter().map(|p| p.default).collect();
    on[2] = 1.;
    on[7] = 0.1;
    let mut held = on.clone();
    held[7] = 0.;
    let mut flat = on.clone();
    flat[2] = 0.5;
    host.reset();
    host.render(&on, &mut [0.125; 1024], &mut [-0.125; 1024]);
    for _ in 0..64 {
        host.render(&held, &mut [1e-5; 1024], &mut [-1e-5; 1024]);
        // Two frames restore the bank index. The tone ramp can give
        // the parked bank just one update before it stops again.
        host.render(&flat, &mut [1e-5; 2], &mut [-1e-5; 2]);
    }
    let mut l = [1e-5; 64];
    let mut r = [-1e-5; 64];
    host.render(&on, &mut l, &mut r);
    for sample in l.into_iter().chain(r) {
        assert!(
            (2e-5..5e-5).contains(&sample.abs()),
            "CStrip2 Bass output {sample}"
        );
    }
}

pub(super) fn strip_output_after_cut(host: &mut Offline<'_>) {
    let mut on: Vec<_> = host.desc.params.iter().map(|p| p.default).collect();
    let (freq, cut) = if host.desc.name == "CStrip" {
        (5, 7)
    } else {
        (4, 6)
    };
    on[2] = 1.;
    on[freq] = 0.;
    host.reset();
    for _ in 0..8 {
        host.render(&on, &mut [0.125; 1024], &mut [-0.125; 1024]);
    }
    // A closed Gate or maximum HiCap supplies zero to the EQ
    // even while the host continues sending the same samples.
    on[cut] = 1.;
    let mut flat = on.clone();
    flat[2] = 0.5;
    for _ in 0..64 {
        host.render(&flat, &mut [0.125; 1024], &mut [-0.125; 1024]);
        host.render(&on, &mut [0.125], &mut [-0.125]);
    }
    let mut l = [0.125; 64];
    let mut r = [-0.125; 64];
    host.render(&on, &mut l, &mut r);
    for sample in l.into_iter().chain(r) {
        assert!(
            sample.abs() < 1e-6,
            "{} closed input {sample}",
            host.desc.name
        );
    }
}
