use super::{Offline, check_rates};

#[test]
fn infinity_damping_edits_do_not_amplify_silence() {
    for name in ["Infinity", "Infinity2"] {
        check_rates(name, &[44_100.], |host| {
            let second = name == "Infinity2";
            let blocks = if second { 16_384 } else { 87_382 };
            for impulse_amplitude in [0., 1e-6, -1e-6] {
                host.reset();
                let mut peak = 0_f64;
                let mut position = 0;
                let mut quiet = 0_f64;
                for i in 0..blocks {
                    let mut left = [0.; 3];
                    if i == 0 {
                        left[0] = impulse_amplitude;
                    }
                    let mut right = [0.; 3];
                    let damping = if i % 2 == 0 { 1. } else { 0. };
                    let params: &[f32] = if second {
                        &[1., 0., damping, 0., 1., 1.]
                    } else {
                        &[1., damping, 0., 1.]
                    };
                    host.render(params, &mut left, &mut right);
                    for (j, x) in left.into_iter().enumerate() {
                        if x.abs() > peak {
                            position = 3 * i + j;
                            peak = x.abs();
                        }
                        quiet = quiet.max(right[j].abs());
                    }
                }
                assert!(
                    peak < 1e-6,
                    "{name} grew to {peak} after {impulse_amplitude}"
                );
                assert!(quiet < 1e-18, "{name} excited the silent lane: {quiet}");
                if impulse_amplitude == 0. {
                    assert!(peak < 1e-18, "{name} generated {peak} from silence");
                } else {
                    // The former positive denormal guard raised the
                    // Infinity return above 5e-8. With a 1e-21 floor
                    // (above the guard threshold) the impulse alone
                    // gives these peaks on both host precision paths.
                    let (at, expected) = if second {
                        (164, 1.057933e-7)
                    } else {
                        (1103, 4.296022e-8)
                    };
                    assert_eq!(position, at, "{name}");
                    assert!((peak - expected).abs() < 1e-12, "{name} returned {peak}");
                }
            }
            if second {
                check_wrap(host);
                check_room_history(host);
            }
        });
    }
}

// At this length line H reaches the adjacent slot on the last
// frame. Shrinking the room skips that slot on the next frame.
fn check_wrap(host: &mut Offline<'_>) {
    host.reset();
    let mut left = [0.; 48];
    left[47] = 1.;
    host.render(&[1., 1., 0., 0., 0., 1.], &mut left, &mut [0.; 48]);
    for cycle in 0..256 {
        let mut l = [0.; 47];
        host.render(&[1., 0., 0., 0., 0., 1.], &mut l, &mut [0.; 47]);
        let mut last = [0.];
        host.render(&[1., 0.015, 1., 0., 0., 1.], &mut last, &mut [0.]);
        if cycle == 0 {
            assert!(last[0] > 0.003);
        }
        if cycle > 64 {
            assert!(l.into_iter().chain(last).all(|x| x.abs() < 1e-6));
        }
    }
}

fn check_room_history(host: &mut Offline<'_>) {
    for (pause, damping, allpass) in [
        (40, 0., 0.),
        (15840, 0., 0.),
        (15839, 1., 0.),
        (16384, 0., 1.),
        (16384, 1., 1.),
    ] {
        host.reset();
        let mut left = [0.; 80];
        let n = if allpass == 1. || pause == 40 { 80 } else { 48 };
        left[n - 1] = 1.;
        let open = [1., 1., damping, allpass, 0., 1.];
        host.render(&open, &mut left[..n], &mut [0.; 80][..n]);
        for i in (0..pause).step_by(1024) {
            let count = (pause - i).min(1024);
            host.render(
                &[1., 0., damping, allpass, 0., 1.],
                &mut [0.; 1024][..count],
                &mut [0.; 1024][..count],
            );
        }
        let mut peak = 0_f64;
        let mut returns = Vec::new();
        for _ in 0..16 {
            let mut l = [0.; 1024];
            let mut r = l;
            host.render(&open, &mut l, &mut r);
            returns.extend(l);
            for x in l.into_iter().chain(r) {
                peak = peak.max(x.abs());
            }
        }
        if pause == 40 {
            // The old wrap landed all eight lines on one slot. They
            // now arrive at their actual lengths. A short tap at age d
            // spent (80-d) fade steps, leaving this much for the long
            // tap. Allow the arcsine decoder's small gain above unity.
            for d in [47, 53, 59, 61, 67, 71, 73, 79] {
                let start = d * 100 - pause - 1;
                let area = returns[start..start + 90].iter().sum::<f64>();
                let expected = (1. - (80 - d) as f64 * 500. / 44100.) / 8.;
                assert!((area - expected).abs() < 0.0001, "line {d} returned {area}");
            }
            let area = returns.iter().sum::<f64>();
            assert!((area - 1.).abs() < 0.001, "total {area}");
            assert!((0.045..0.046).contains(&peak));
        } else {
            assert!(peak < 1e-6, "old room returned {peak}");
        }
    }
}

// An impulse can remain in a slot just beyond a shortened delay.
// Subtract the matching silent run so the seeded noise cancels.
fn plate_return(host: &mut Offline<'_>, bass: bool, pause: usize) -> f64 {
    let normal = [1., 0., 1., 0., 1.];
    let (prime, closed, open) = if bass {
        // Reach the outer half of the bass line, then halve DeRez.
        (17 * 1024 + 1, [1., 0., 0.5, 0., 1.], normal)
    } else {
        (1, normal, [1., 0., 1., 1., 1.])
    };
    let mut render = |impulse_amplitude| {
        host.reset();
        let mut output = Vec::with_capacity(36 * 2048);
        for (stage, controls, frames) in
            [(0, normal, prime), (1, closed, pause), (2, open, 36 * 1024)]
        {
            for start in (0..frames).step_by(1024) {
                let n = (frames - start).min(1024);
                let mut left = [0.; 1024];
                let mut right = left;
                if stage == 0 && start + n == prime {
                    left[n - 1] = impulse_amplitude;
                }
                host.render(&controls, &mut left[..n], &mut right[..n]);
                if stage == 2 {
                    output.extend_from_slice(&left[..n]);
                    output.extend_from_slice(&right[..n]);
                }
            }
        }
        output
    };
    render(1.)
        .into_iter()
        .zip(render(0.))
        .map(|(x, y)| (x - y).abs())
        .fold(0., f64::max)
}

fn check_plate_predelay(host: &mut Offline<'_>) {
    let name = host.desc.name;
    assert!(plate_return(host, false, 300) > 0.005, "{name}");
    let old = plate_return(host, false, 128 * 1024);
    assert!(old < 1e-6, "{name} predelay returned {old}");
}

// Lower DeRez after the impulse reaches a predelay slot above
// the new length. Slow and then sparsely advance the tank clock.
// Subtract the same run without the impulse to cancel the noise guards.
fn check_slow_predelay<const N: usize>(host: &mut Offline<'_>, open: [f32; N], index: usize) {
    let name = host.desc.name;
    let mut slow = open;
    slow[index] = 0.;
    let mut run = |impulse_amplitude, gap: usize, sparse| {
        host.reset();
        let mut l = [0.; 399];
        l[198] = impulse_amplitude;
        host.render(&open, &mut l, &mut [0.; 399]);
        let mut render_silence = |settings: &[f32], frames: usize| {
            for start in (0..frames).step_by(1024) {
                let n = (frames - start).min(1024);
                host.render(settings, &mut [0.; 1024][..n], &mut [0.; 1024][..n]);
            }
        };
        render_silence(&slow, 1);
        render_silence(&slow, gap - 1);
        if sparse {
            // One full-speed frame per 2,000 keeps the write head
            // moving in the long line without a wrap until after the read.
            for _ in 0..100 {
                render_silence(&slow, 1);
                render_silence(&slow, 1998);
                render_silence(&open, 1);
            }
        }
        render_silence(&open, 1);
        let mut result = Vec::with_capacity(128 * 1024);
        for _ in 0..64 {
            let mut l = [0.; 1024];
            let mut r = l;
            host.render(&open, &mut l, &mut r);
            result.extend(l);
            result.extend(r);
        }
        result
    };
    for (gap, sparse) in [
        (300, false),
        (131_072, false),
        (2_001, true),
        (18_009, true),
        (20_010, true),
    ] {
        let peak = run(0.125, gap, sparse)
            .into_iter()
            .zip(run(0., gap, sparse))
            .map(|(a, b)| (a - b).abs())
            .fold(0., f64::max);
        if gap == 300 {
            assert!(peak > 1e-4, "{name} lost a recent impulse");
        } else {
            assert!(peak < 1e-6, "{name} returned {peak} after {gap} frames");
        }
    }
}

#[test]
fn early_reflections_keep_a_recent_predelay_through_clock_changes() {
    for name in ["kBeyond", "kCathedral4", "kCosmos"] {
        check_rates(name, &[44_100.], |host| {
            check_slow_predelay(host, [0., 1., 1., 1., 1., 1.], 1);
        });
    }
}

#[test]
fn modulated_plates_preserve_recent_impulses_and_expire_skipped_slots() {
    for name in ["kPlate140", "kPlate240"] {
        check_rates(name, &[44_100.], |host| {
            check_plate_predelay(host);
            assert!(plate_return(host, true, 8192) > 0.005, "{name}");
            check_plate_bias(host);
            check_slow_predelay(host, [1., 0., 1., 1., 1.], 2);
            let old = plate_return(host, true, 192 * 1024);
            assert!(old < 1e-6, "{name} bass returned {old}");
        });
    }
}

#[test]
fn nonlinear_space_releases_dc_and_abandoned_delays() {
    check_rates("NonlinearSpace", &[44_100.], |host| {
        check_sustain(host, &mut [0., 1., 1., 1., 0.5, 1.]);
        check_nonlinear_room(host);
        for cut in [0., 1e-8] {
            host.reset();
            for i in 0..12 {
                let mut l = [0.; 1024];
                if i < 4 {
                    for pair in l.as_chunks_mut::<2>().0 {
                        pair.copy_from_slice(&[-0.125, 0.125]);
                    }
                }
                let mut r = l.map(|x| -x);
                let treble = if i < 4 { 1. } else { cut };
                host.render(&[0.3, 0.5, treble, 0.5, 0.5, 1.], &mut l, &mut r);
                if i == 3 {
                    assert!(r[1023].abs() > 0.05);
                }
                if i == 11 {
                    assert!(l.into_iter().chain(r).all(|x| x.abs() < 1e-6));
                }
            }
        }
    });
}

#[test]
fn hall_predictors_do_not_build_a_tone_from_silence() {
    for name in ["kGuitarHall", "kCathedral3"] {
        check_rates(name, &[44_100.], |host| {
            let slow = [0., 1., 0.19, 0., 1.];
            host.render(&slow, &mut [0.], &mut [0.]);
            for _ in 0..32768 {
                for (params, n) in [([0., 1., 1., 0., 1.], 4), (slow, 6)] {
                    let mut l = [0.; 6];
                    let mut r = l;
                    host.render(&params, &mut l[..n], &mut r[..n]);
                    assert!(l.into_iter().chain(r).all(|x| x.abs() < 1e-5), "{name}");
                }
            }
            check_slow_predelay(host, [0.5, 0., 1., 1., 1.], 2);
        });
    }
}

// Charge the bias in one direction before reversing the input at high
// regeneration. A stuck bias sustained a DC offset near full scale.
fn check_plate_bias(host: &mut Offline<'_>) {
    for regen in [1., 1_f32.next_down()] {
        host.reset();
        for block in 0..208 {
            let (input, amount) = match block {
                0..8 => (-0.125, 0.),
                8..16 => (0.5, regen),
                _ => (0., regen),
            };
            let mut left = [input; 1024];
            let mut right = [-input; 1024];
            host.render(&[1., amount, 1., 0., 1.], &mut left, &mut right);
            if block == 16 {
                assert!(left.iter().any(|x| x.abs() > 0.01));
            }
            if block >= 192 {
                assert!(
                    left.into_iter().chain(right).all(|x| x.abs() < 0.1),
                    "{}",
                    host.desc.name
                );
            }
        }
    }
}

// At full feedback the impulse response should persist. With silent input
// the noise guard can build up DC that appears when feedback drops.
fn check_sustain(host: &mut Offline<'_>, controls: &mut [f32]) {
    for (impulse_amplitude, delayed) in [(0., false), (0., true), (0.125, false)] {
        host.reset();
        let mut tail = 0_f64;
        for block in 0..1032 {
            let mut l = [0.; 1024];
            let mut r = l;
            if block == 0 {
                l[0] = impulse_amplitude;
                r[0] = -impulse_amplitude;
            }
            controls[1] = if (delayed && block < 4) || block >= 1024 {
                0.
            } else {
                1.
            };
            host.render(controls, &mut l, &mut r);
            if impulse_amplitude == 0. {
                assert!(
                    l.iter().chain(&r).all(|x| x.abs() < 1e-7),
                    "{} block {block}",
                    host.desc.name
                );
            } else if (1008..1024).contains(&block) {
                for x in l.into_iter().chain(r) {
                    tail = tail.max(x.abs());
                }
            }
        }
        if impulse_amplitude != 0. {
            assert!(tail > 0.0001, "{} {tail}", host.desc.name);
        }
    }
}

#[test]
fn coat_reverbs_sustain_an_impulse_without_building_dc_on_silence() {
    check_rates("CreamCoat", &[44_100.], |host| {
        check_sustain(host, &mut [0., 1., 1., 0., 1.]);
        check_slow_predelay(host, [0., 0., 1., 1., 1.], 2);
    });
    check_rates("CrunchCoat", &[44_100.], |host| {
        check_sustain(host, &mut [0., 1., 1., 1.]);
        // One second of negative input speeds up the clock. At DeRez
        // 0.25 it should now take over 3,000 frames for the end of the
        // sound to travel through even the shortest path in this room.
        host.reset();
        for _ in 0..44 {
            host.render(&[0., 0., 1., 1.], &mut [-0.5; 1024], &mut [-0.5; 1024]);
        }
        for _ in 0..3 {
            let mut l = [0.; 1024];
            let mut r = l;
            host.render(&[0., 0., 0.25, 1.], &mut l, &mut r);
            assert!(l.into_iter().chain(r).all(|x| x > 0.99));
        }
    });
}

// The three comb reads must stay adjacent when the ring shrinks.
// With empty histories, starting in either room gives the same return.
fn check_nonlinear_room(host: &mut Offline<'_>) {
    let long = [1., 0., 0.5, 1., 0.5, 1.];
    let short = [0., 0., 0.5, 1., 0.5, 1.];
    let mut render = |start: &[f32]| {
        host.reset();
        host.render(start, &mut [0.; 128], &mut [0.; 128]);
        let mut l = [0.; 1024];
        l[1] = 0.5;
        let mut r = l;
        host.render(&short, &mut l, &mut r);
        assert!(r[761] > 0.005);
        (l, r)
    };
    assert!(render(&short) == render(&long));
    for pause in [300, 73_200] {
        host.reset();
        host.render(&long, &mut [0., 0., 1.], &mut [0.; 3]);
        for i in (0..pause).step_by(1024) {
            let n = (pause - i).min(1024);
            host.render(&short, &mut [0.; 1024][..n], &mut [0.; 1024][..n]);
        }
        let mut peak = 0_f64;
        for _ in 0..8 {
            let mut l = [0.; 1024];
            let mut r = l;
            host.render(&long, &mut l, &mut r);
            for x in l.into_iter().chain(r) {
                peak = peak.max(x.abs());
            }
        }
        if pause == 300 {
            assert!(peak > 0.01);
        } else {
            assert!(peak < 1e-6);
        }
    }
}

#[test]
fn cathedral_gain_recovers_after_overload() {
    check_rates("kCathedral", &[44_100.], |host| {
        check_overload(host, &[1.]);
    });
}

#[test]
fn chamber_gain_recovers_after_a_focused_reflection() {
    check_rates("kChamberAR", &[44_100.], |host| {
        check_focused_reflection(host, &[1., 0., 0., 0., 1.], 0.03125);
    });
}

fn check_plate_recovery(name: &str, level: f64) {
    check_rates(name, &[44_100.], |host| {
        check_plate_predelay(host);
        let params = &[1., 0.5, 1., 0., 1.];
        check_overload(host, params);
        check_focused_reflection(host, params, level);
    });
}

#[test]
fn plate_a_gain_recovers_after_overload() {
    check_plate_recovery("kPlateA", 0.1875);
}

#[test]
fn plate_b_gain_recovers_after_overload() {
    check_plate_recovery("kPlateB", 0.25);
}

#[test]
fn plate_c_gain_recovers_after_overload() {
    check_plate_recovery("kPlateC", 0.0625);
}

#[test]
fn plate_d_gain_recovers_after_overload() {
    check_plate_recovery("kPlateD", 0.125);
}

fn probe_peaks(host: &mut Offline<'_>, params: &[f32], level: f64, warmup: usize) -> [f64; 2] {
    let mut peaks = [0f64; 2];
    for block in 0..warmup + 16 {
        let mut l = std::array::from_fn::<_, 1024, _>(|i| {
            level * ((block * 1024 + i) as f64 * std::f64::consts::TAU * 997. / host.rate).sin()
        });
        let mut r = l;
        host.render(params, &mut l, &mut r);
        if block >= warmup {
            for (peak, channel) in peaks.iter_mut().zip([&l, &r]) {
                for sample in channel {
                    *peak = peak.max(sample.abs());
                }
            }
        }
    }
    peaks
}

fn check_overload(host: &mut Offline<'_>, params: &[f32]) {
    let name = host.desc.name;
    let cathedral = name == "kCathedral";
    let mut measure = |loaded: bool| {
        host.reset();
        if cathedral {
            let attack = if loaded { 128. } else { 0. };
            host.render(params, &mut [attack], &mut [attack]);
        } else {
            // A polarity reversal after sustained input also
            // reaches the detector behind kPlateD's sine stage.
            for block in 0..8 {
                let mut left = std::array::from_fn::<_, 1024, _>(|i| {
                    let ramp = ((block * 1024 + i + 1) as f64 / 4096.).min(1.);
                    if loaded { -1.6 * ramp } else { 0. }
                });
                let mut right = left;
                host.render(params, &mut left, &mut right);
            }
            let attack = if loaded { 6. } else { 0. };
            host.render(params, &mut [attack], &mut [attack]);
        }
        for block in 0..if cathedral { 862 } else { 100 } {
            let mut l = [0.; 1024];
            let mut r = l;
            host.render(params, &mut l, &mut r);
            if cathedral && block >= 8 {
                assert!(
                    l.iter().chain(&r).all(|x| x.abs() < 0.02),
                    "tail grew on block {block}"
                );
            }
        }
        probe_peaks(host, params, 0.0625, 16)
    };
    let before = measure(false);
    let after = measure(true);
    for (fresh, after_overload) in before.into_iter().zip(after) {
        assert!(
            fresh > 0.01 && (after_overload - fresh).abs() < fresh * 0.01,
            "{name} {fresh} vs {after_overload}"
        );
    }
}

fn check_focused_reflection(host: &mut Offline<'_>, params: &[f32], level: f64) {
    let name = host.desc.name;
    host.reset();
    // Time-reverse the signs of the room's response so that many
    // small reflections reach just one channel at the same time.
    let mut response = vec![[0.; 2]; 8192];
    for (i, chunk) in response.as_chunks_mut::<1024>().0.iter_mut().enumerate() {
        let mut l = [0.; 1024];
        if i == 0 {
            l[1] = 0.125;
        }
        let mut r = l;
        host.render(params, &mut l, &mut r);
        for ((out, a), b) in chunk.iter_mut().zip(l).zip(r) {
            *out = [a, b];
        }
    }
    let mut measure = |side: usize, amplitude: f64| {
        host.reset();
        for chunk in response.rchunks_exact(1024) {
            let mut l = std::array::from_fn::<_, 1024, _>(|i| {
                let h = chunk[1023 - i][side];
                if h.abs() < 1e-6 {
                    0.
                } else {
                    amplitude.copysign(h)
                }
            });
            let mut r = l;
            host.render(params, &mut l, &mut r);
        }
        for _ in 0..300 {
            host.render(params, &mut [0.; 1024], &mut [0.; 1024]);
        }
        probe_peaks(host, params, 0.03125, 0)
    };
    let reference = measure(0, 0.);
    for side in 0..2 {
        for (expected, actual) in reference.into_iter().zip(measure(side, level)) {
            assert!(
                expected > 0.01 && (actual - expected).abs() < 0.01 * expected,
                "{name} side {side} expected {expected}, got {actual}"
            );
        }
    }
}

#[test]
fn pocket_verbs_updates_zarathu_feedback_in_every_two_tap_mode() {
    check_rates("PocketVerbs", &[44_100., 192_000.], |host| {
        for mode in [0.4, 0.6, 0.8] {
            host.reset();
            // One initial design tick in Room, then two in Chamber.
            let stride = host.rate / 44100.;
            let first = stride as usize;
            let second = (3. * stride) as usize - first;
            host.render(
                &[0.6, 0., 0., 1.],
                &mut vec![0.5; first],
                &mut vec![-0.25; first],
            );
            host.render(
                &[0., 0., 0., 1.],
                &mut vec![0.; second],
                &mut vec![0.; second],
            );
            // Give each mode the same 65,536 tank updates before
            // listening for Zarathu feedback at the new host rate.
            let blocks = (64 * host.rate as usize).div_ceil(44100);
            for _ in 0..blocks {
                host.render(&[mode, 0., 0., 1.], &mut [0.; 1024], &mut [0.; 1024]);
            }
            for block in 0..16 {
                let mut l = [0.; 1024];
                let mut r = l;
                host.render(&[1., 0., 0., 1.], &mut l, &mut r);
                for x in l.into_iter().chain(r) {
                    assert!(x.abs() < 1e-6, "mode {mode}, block {block}, output {x}");
                }
            }
        }
    });
}

#[test]
fn rockstar2_distance_cannot_recall_a_decayed_tail() {
    check_rates("kRockstar2", &[44_100., 48_000., 192_000.], |host| {
        check_first_distance_change(host);
        for downrez in [0.5, 1.] {
            let far = [0., 0.75, downrez, 1., 1.];
            let near = [0., 0.75, downrez, 0., 1.];
            for sparse in [false, true] {
                host.reset();
                let blocks = if downrez == 1. && host.rate <= 48_000. {
                    2
                } else {
                    32
                };
                for i in 0..blocks {
                    let level = if i < blocks / 2 { 0.25 } else { 0.125 };
                    host.render(&far, &mut [level; 1024], &mut [-0.125; 1024]);
                }
                if sparse {
                    host.render(&near, &mut [0.; 128], &mut [0.; 128]);
                    for _ in 0..64 {
                        host.render(&near, &mut [0.; 1024], &mut [0.; 1024]);
                        host.render(&near, &mut [0.; 1023], &mut [0.; 1023]);
                        host.render(&far, &mut [0.], &mut [0.]);
                    }
                } else {
                    for _ in 0..132 {
                        host.render(&near, &mut [0.; 1024], &mut [0.; 1024]);
                    }
                }
                for block in 0..8 {
                    let mut l = [0.; 1024];
                    let mut r = l;
                    host.render(&far, &mut l, &mut r);
                    let peak = l.into_iter().chain(r).map(f64::abs).fold(0., f64::max);
                    assert!(
                        peak < 1e-4,
                        "DownRez {downrez}, sparse {sparse}, block {block}, peak {peak}"
                    );
                }
            }
        }
    });
}

fn check_first_distance_change(host: &mut Offline<'_>) {
    let near = [0., 0.75, 0.5, 0., 1.];
    let far = [0., 0.75, 0.5, 1., 1.];
    host.reset();
    // On the 48 kHz design clock the inner filter updates every
    // third frame. Hit an update exactly there and exercise the same
    // host edit on both sides of that clock.
    for block in 0..=32 {
        let mut left: [f64; 1024] =
            std::array::from_fn(|i| 0.25 + ((block * 1024 + i) % 5) as f64 * 0.125);
        let n = if block == 32 { 1 } else { 1024 };
        host.render(&near, &mut left[..n], &mut [-0.125; 1024][..n]);
    }
    host.render(&far, &mut [0.125], &mut [-0.125]);
    host.render(&near, &mut [0.; 1024], &mut [0.; 1024]);
    host.render(&near, &mut [0.; 1023], &mut [0.; 1023]);
    // Both banks now run continuously. Pin each block of the corrected
    // C++ replay, including the independent room tone and the early
    // response to the second move.
    // At 44.1 and 192 kHz, advancing the converter by one frame moves
    // a boundary sample into the preceding 1,024-frame measurement.
    let peaks = match host.rate as u32 {
        44100 => [0.066959124, 0.161508771, 0.193511432, 0.224375281],
        48000 => [0.066492094, 0.142112657, 0.193507106, 0.215744230],
        192000 => [0.120988870, 0.113893491, 0.037786634, 0.058600293],
        _ => unreachable!(),
    };
    for expected in peaks {
        let mut left = [0.; 1024];
        let mut right = left;
        host.render(&far, &mut left, &mut right);
        let peak = left
            .into_iter()
            .chain(right)
            .map(f64::abs)
            .fold(0., f64::max);
        assert!(
            (peak - expected).abs() < 1e-7,
            "first distance change, peak {peak}, expected {expected}"
        );
    }
}
