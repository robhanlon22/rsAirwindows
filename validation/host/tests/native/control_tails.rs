//! Changing a control as input stops must not magnify old filter or
//! delay samples. Exercise the two channels with different spectra.
use super::{find, load_small};
use airwindows_host::Vst3;

fn check_tail(name: &str, control: &str, limit: f64) {
    let d = find(name);
    let mut plugin = load_small(d);
    let index = d
        .params
        .iter()
        .position(|p| p.name == control)
        .expect("control");
    let mut values: Vec<_> = d.params.iter().map(|p| p.default).collect();
    for process in [Vst3::process, Vst3::process_f32] {
        for rate in [
            44_100., 48_000., 88_200., 96_000., 132_300., 176_400., 192_000.,
        ] {
            // Test just inside the range as well as hard bypass. Include
            // rises and cuts, excluding holds at the maximum shelf boost.
            for (start, end) in [
                (0., 1.),
                (0.000051, 1.),
                (0.01, 1.),
                (0.5, 1.),
                (0.999949, 0.),
                (1., 0.000051),
                (1., 0.5),
            ] {
                plugin.reset();
                let mut left = [0.; 1024];
                let mut right = left;
                for (i, (l, r)) in left.iter_mut().zip(&mut right).enumerate() {
                    if i < 512 {
                        *l = (i as f64 * 0.028).sin() * 0.125;
                        *r = -*l * 0.5;
                    } else {
                        *l = if i % 2 == 1 { 0.125 } else { -0.125 };
                        *r = (i as f64 * 0.19).sin() * 0.08;
                    }
                }
                values[index] = start;
                process(&mut plugin, rate, &values, &mut left, &mut right);
                left.fill(0.);
                right.fill(0.);
                values[index] = end;
                process(&mut plugin, rate, &values, &mut left, &mut right);
                // Frames already queued at the prior gain are not a
                // filter tail. Check from the first affected output.
                let mut delay = d.latency_at(rate) as usize;
                if matches!(name, "Baxandall" | "Baxandall2" | "Baxandall3") {
                    // At an off-grid edit the next alternating bank sees
                    // the new shelf setting on the next 44.1 kHz tick.
                    let first = (left.len() as f64 * 44_100. / rate).ceil();
                    delay += (first * rate / 44_100.).ceil() as usize - left.len();
                }
                for &sample in left[delay..].iter().chain(&right[delay..]) {
                    assert!(
                        sample.abs() < limit,
                        "{name} {control} {start} -> {end} at {rate} Hz returned {sample} on silence"
                    );
                }
            }
        }
    }
}

#[test]
fn changing_drive_does_not_amplify_buffered_audio() {
    for name in [
        "Discontinuity",
        "Distance3",
        "ConsoleXChannel",
        "ConsoleXPre",
        "ConsoleXBuss",
    ] {
        check_tail(name, "Operating Level", 0.125);
    }
    for name in [
        "Discontapeity",
        "ConsoleHChannel",
        "ConsoleHPre",
        "ConsoleX2Channel",
        "ConsoleX2Pre",
    ] {
        check_tail(name, "Tape Drive", 0.3);
    }
}

#[test]
fn moving_a_crossover_does_not_pump_the_filters() {
    for (name, control) in [
        ("Isolator2", "Frequency"),
        ("Isolator3", "Isolation"),
        ("Isolator3", "Q"),
        ("ConsoleHBuss", "Highpass"),
        ("ConsoleHBuss", "Lowpass"),
        ("ConsoleXBuss", "Highpass"),
        ("ConsoleXBuss", "Lowpass"),
    ] {
        check_tail(name, control, 0.2);
    }
}

#[test]
fn a_shelf_boost_does_not_retroactively_boost_the_other_bank() {
    for name in ["Baxandall", "Baxandall2", "Baxandall3", "DubPlate2"] {
        check_tail(name, "Bass", 0.25);
        check_tail(name, "Treble", 0.25);
    }
}

#[test]
fn a_shelf_cut_at_a_shared_zero_crossing_keeps_the_live_ramp() {
    for name in ["Baxandall", "Baxandall2", "Baxandall3"] {
        let d = find(name);
        let mut fx = load_small(d);
        for process in [Vst3::process, Vst3::process_f32] {
            for rate in [44_100., 48_000., 96_000.] {
                let offset = d.latency_at(rate) as usize;
                for i in 0..d.params.len() {
                    let [held, cut] = [1., 0.].map(|end| {
                        fx.reset();
                        let mut p = vec![0.5; d.params.len()];
                        p[i] = 1.;
                        let mut l: Vec<_> = (0..1024)
                            .map(|j| {
                                0.125
                                    * ((f64::from(j) - 640.) * std::f64::consts::TAU * 9970. / rate)
                                        .sin()
                            })
                            .collect();
                        let mut r = l.clone();
                        process(&mut fx, rate, &p, &mut l[..640], &mut r[..640]);
                        p[i] = end;
                        process(&mut fx, rate, &p, &mut l[640..], &mut r[640..]);
                        l[640 + offset]
                    });
                    assert!(
                        (held - cut).abs() < 0.02,
                        "{name} control {i} at {rate}: {held} -> {cut}"
                    );
                }
            }
        }
    }
}

#[test]
fn purest_gain_and_fade_return_to_bit_exact_unity() {
    for name in ["PurestGain", "PurestFade"] {
        let mut p = load_small(find(name));
        for render in [Vst3::process, Vst3::process_f32] {
            for start in [[0., 1.], [1., 1.], [0.5, 0.], [0.25, 0.375]] {
                p.reset();
                render(&mut p, 44_100., &start, &mut [0.25; 1024], &mut [0.; 1024]);
                let unity = [0.5, 1.];
                let mut first = [0.25];
                render(&mut p, 44_100., &unity, &mut first, &mut [0.]);
                assert_ne!(first[0], 0.25, "{name} skipped the ramp from {start:?}");
                // Slow Fade takes more than 110,000 samples to settle.
                for _ in 0..128 {
                    render(&mut p, 44_100., &unity, &mut [0.25; 1024], &mut [0.; 1024]);
                }
                let mut l = [0.25, -0.125, 0., 1.];
                let mut r = [0.; 4];
                render(&mut p, 44_100., &unity, &mut l, &mut r);
                assert_eq!(l, [0.25, -0.125, 0., 1.], "{name} from {start:?}");
                assert_eq!(r, [0.; 4], "{name} added noise at unity");
            }
        }
    }
}

#[test]
fn purest_float_mute_does_not_reintroduce_dither() {
    for name in ["PurestGain", "PurestFade"] {
        let mut p = load_small(find(name));
        let mut l = [0.25; 64];
        let mut r = [-0.25; 64];
        p.process_f32(44_100., &[0.5, 0.], &mut l, &mut r);
        assert_eq!([l, r], [[0.; 64]; 2], "{name} at mute");
        p.reset();
        // A vanishing fade may round only one channel to zero.
        let mut l = [1e-10; 64];
        let mut r = [0.5; 64];
        p.process_f32(44_100., &[0.5, 1e-36], &mut l, &mut r);
        assert_eq!(l, [0.; 64], "{name} underflow");
        assert!(
            r.iter().all(|x| *x > 4.9e-37 && *x < 5.1e-37),
            "{name} quiet signal"
        );
    }
}

#[test]
fn purest_fade_and_gain_follow_physical_time() {
    for name in ["PurestGain", "PurestFade"] {
        let mut p = load_small(find(name));
        for rate in [44_100., 48_000., 88_200., 96_000., 176_400., 192_000.] {
            for (level, fade) in [(0.5, 0.), (0.5, 0.7), (0.25, 1.)] {
                p.reset();
                let mut l = [0.25 + f64::EPSILON];
                p.process(rate, &[0.5, 1.], &mut l, &mut [0.]);
                assert_eq!(l[0], 0.25 + f64::EPSILON);
                let frames = (rate / 100.) as usize;
                let mut signal = vec![0.25; frames];
                for block in signal.chunks_mut(512) {
                    p.process(rate, &[level, fade], block, &mut [0.; 512][..block.len()]);
                }
                if fade == 1. {
                    // Reproduce the changing divisor independently at the
                    // design rate. All runs finish at exactly ten ms.
                    let mut speed = 2. * (700. * 0.9999 - 0.01);
                    let mut gain = 1.;
                    for _ in 0..441 {
                        speed = speed * 0.9999 - 0.01;
                        gain = (gain * speed + 0.1) / (1. + speed);
                    }
                    assert!(
                        (signal[frames - 1] - 0.25 * gain).abs() < 1e-5,
                        "{name} {rate}: {}",
                        signal[frames - 1]
                    );
                } else {
                    let fade = f64::from(fade);
                    let speed = if name == "PurestGain" {
                        4000.
                    } else {
                        44_100. * 0.004 / fade.max(0.0027)
                    };
                    for i in [0, frames - 1] {
                        let intervals = (i + 1) as f64 * 44_100. / rate;
                        let expected =
                            0.25 * (fade + (1. - fade) * (speed / (speed + 1.)).powf(intervals));
                        assert!(
                            (signal[i] - expected).abs() < 1e-12,
                            "{name} {rate}: {}",
                            signal[i]
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn voltage_moves_continuously_and_settles_on_the_exact_offset() {
    let mut p = load_small(find("DCVoltage"));
    for rate in [44100., 48000., 96000., 192000.] {
        p.reset();
        p.process(rate, &[0.5], &mut [0.], &mut [0.]);
        let mut l = [0.; 1024];
        let mut r = l;
        p.process(rate, &[1.], &mut l, &mut r);
        assert_eq!(l, r);
        assert!(l[0] >= 0. && l[0] < 0.015);
        for w in l.windows(2) {
            assert!((0.0..=0.025).contains(&(w[1] - w[0])));
        }
        assert_eq!(l[1023], 1.);
    }
}

#[test]
fn an_eighty_db_rise_cannot_multiply_the_first_sample() {
    for name in ["PurestGain", "PurestFade"] {
        let mut p = load_small(find(name));
        for rate in [44_100., 48_000., 96_000., 192_000.] {
            p.reset();
            let mut last = [0.25];
            p.process(rate, &[0., 1.], &mut last, &mut [0.]);
            let start = last[0];
            let mut signal = vec![0.25; (rate / 100.) as usize];
            for block in signal.chunks_mut(127) {
                p.process(rate, &[1., 1.], block, &mut [0.; 127][..block.len()]);
            }
            for &sample in &signal {
                let db = 20. * (sample / last[0]).log10();
                assert!(
                    db > 0. && db <= 0.1 * 44_100. / rate + 1e-10,
                    "{name} {rate} {db}"
                );
                last[0] = sample;
            }
            let rise = 20. * (last[0] / start).log10();
            assert!((rise - 44.1).abs() < 1e-8, "{name} {rate} {rise}");
        }
    }
}
