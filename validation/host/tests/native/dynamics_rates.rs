//! Compare envelope time in seconds, not in callback counts.
use super::{
    find, load_small,
    rates::{check_response, rate_controls},
    render_in_blocks,
};
use airwindows_host::Vst3;
use std::f64::consts::{LN_10, TAU};
const RATES: [usize; 6] = [44_100, 48_000, 88_200, 96_000, 176_400, 192_000];

#[test]
fn gain_and_polarity_banks_keep_their_response() {
    // 0.68 on continuous controls and fully wet. Each target was
    // measured at the 44.1 kHz design rate using the same 300 ms chord.
    for (name, db, tolerance) in [
        ("Dynamics", -3.154, 0.025),
        ("DynamicsMono", -3.154, 0.025),
        ("Dynamics2", 0.005, 0.006),
        ("Dynamics2Mono", 0.011, 0.006),
        ("Dynamics3", -2.731, 0.012),
        ("Dynamics3Mono", -2.727, 0.012),
        ("Dynamics4", 10.466, 0.015),
        ("Dynamics4Mono", 10.466, 0.015),
        ("Gatelope", -4.561, 0.04),
        ("Gatelinked", -4.561, 0.04),
        ("Pressure6", -1.819, 0.005),
        ("Pressure6Mono", -1.819, 0.005),
        ("Pop3", -0.184, 0.015),
        ("Pop3Mono", -0.137, 0.015),
        ("Logical4", 6.805, 0.008),
        ("PurestSquish", 1.908, 0.025),
        ("BlockParty", 6.861, 0.025),
        ("Podcast", 9.472, 0.06),
        ("PodcastDeluxe", 8.638, 0.03),
        ("Point", 4.780, 0.15),
        ("Pyewacket", 5.004, 0.06),
        ("PyewacketMono", 5.220, 0.09),
        ("Compresaturator", 0.802, 0.005),
        ("PowerSag", -17.185, 0.16),
        ("PowerSag2", -3., 0.02),
        ("Desk4", -1.553, 0.07),
        ("Desk", -0.033, 0.005),
        ("TransDesk", -0.073, 0.005),
        ("TubeDesk", -0.066, 0.005),
    ] {
        check_response(name, &rate_controls(name), db, tolerance);
    }
}

#[test]
fn aura_has_no_response_before_the_attack() {
    let mut fx = load_small(find("Aura"));
    for rate in RATES {
        for render in [Vst3::process, Vst3::process_f32] {
            fx.reset();
            let mut left = [1e-12; 512];
            left[128] = 0.5;
            let mut right = left.map(|x| -x);
            render(&mut fx, rate as f64, &[0.5, 1.], &mut left, &mut right);
            assert_eq!(fx.latency(), 0);
            assert!(
                left[..128]
                    .iter()
                    .chain(&right[..128])
                    .all(|x| x.abs() < 1e-7)
            );
            for (i, expected) in [0.1, 0.16021284].into_iter().enumerate() {
                assert!(
                    (left[128 + i] - expected).abs() < 1e-7,
                    "{rate} Hz, {}",
                    left[128 + i]
                );
                assert!((right[128 + i] + expected).abs() < 1e-7);
            }
        }
    }
}

#[test]
fn curvature_and_slew_keep_their_audible_range() {
    for (name, db, tolerance) in [
        ("Acceleration", -1.234, 0.04),
        ("Acceleration2", -0.542, 0.14),
        ("ToVinyl4", -0.803, 0.05),
        ("UnBox", 4.325, 0.02),
        ("Huge", 12.052, 0.08),
        ("Smooth", -14.430, 0.16),
        ("Slew", -3.655, 0.13),
        ("Sinew", -3.655, 0.13),
        ("GoldenSlew", -2.777, 0.06),
        ("Slew3", -1.622, 0.005),
        ("Slew4Mod", -2.221, 0.08),
        ("PlatinumSlew", -4.330, 0.005),
        ("EverySlew", -3.430, 0.005),
        ("DeBess", -0.490, 0.005),
        ("DeEss", -2.497, 0.005),
    ] {
        check_response(name, &rate_controls(name), db, tolerance);
    }
}

#[test]
fn slew_limits_are_measured_per_second() {
    for name in ["Slew", "Sinew", "GoldenSlew"] {
        let d = find(name);
        for rate in RATES {
            for single in [false, true] {
                let mut l = [0.75; 384];
                let mut r = [-0.75; 384];
                render_in_blocks(d, &[0.75], single, rate as f64, 47, &mut l, &mut r);
                for signal in [l, r] {
                    // 1/256 per design interval. The Sinew cosine
                    // changes very little before quarter amplitude.
                    let i = signal
                        .iter()
                        .position(|v| v.abs() >= 0.25 - 1e-6)
                        .expect("crossing")
                        + 1;
                    // A crossing is observed on the next host frame.
                    // The interpolated midpoint adds half a host period
                    // of uncertainty at the leading edge of the step.
                    let lag = d.latency_at(rate as f64) as usize;
                    let tick = 44_100. / rate as f64;
                    let periods = (i - lag) as f64 * tick;
                    let allowance = if lag > 0 { 1.5 * tick } else { tick };
                    assert!(
                        (63.99..=64. + allowance + 0.02).contains(&periods),
                        "{name} at {rate} took {periods} periods"
                    );
                }
            }
        }
    }
}

#[test]
fn slew_monitors_measure_their_intended_interval_on_a_ramp() {
    for name in [
        "SlewOnly",
        "Monitoring",
        "Monitoring2",
        "Monitoring3",
        "Ditherbox",
    ] {
        let d = find(name);
        let params = if name == "SlewOnly" {
            vec![]
        } else {
            let choice = if name == "Ditherbox" { 22 } else { 3 };
            vec![d.menu_value(0, choice).expect("slew mode") as f32]
        };
        for rate in RATES {
            for single in [false, true] {
                let mut l: [f64; 128] =
                    std::array::from_fn(|i| 0.1 + 200. * i as f64 / rate as f64);
                let mut r = l.map(|x| -x);
                render_in_blocks(d, &params, single, rate as f64, 23, &mut l, &mut r);
                let ticks = if name == "SlewOnly" {
                    rate as f64
                } else {
                    44_100.
                };
                let expected = 200. * LN_10 / ticks;
                for (a, b) in l[16..].iter().zip(&r[16..]) {
                    assert!(
                        (a - expected).abs().max((b + expected).abs()) < 1e-6,
                        "{name} at {rate} gave {a}, {b}"
                    );
                }
            }
        }
    }
}

#[test]
fn slew_filters_cancel_at_the_host_nyquist() {
    // Slew2's antialias residual leaves a small but intentional remainder.
    for (name, amount, limit) in [("Slew2", 1., 0.0001), ("Slew4", 0.375, 1e-7)] {
        for rate in RATES {
            for single in [false, true] {
                let mut l: [f64; 1024] =
                    std::array::from_fn(|i| if i % 2 == 0 { 0.125 } else { -0.125 });
                let mut r = l.map(|x| -x);
                render_in_blocks(
                    find(name),
                    &[amount],
                    single,
                    rate as f64,
                    37,
                    &mut l,
                    &mut r,
                );
                let peak = l[512..]
                    .iter()
                    .chain(&r[512..])
                    .map(|x| x.abs())
                    .fold(0., f64::max);
                assert!(peak < limit, "{name} at {rate} Hz residual peak {peak}");
            }
        }
    }
}

#[test]
fn the_host_and_the_delayed_signal_agree() {
    for (name, periods) in [
        ("BeziComp", 1.),
        ("BeziCompMono", 1.),
        ("SoftGate", 0.),
        ("SoftGateMono", 0.),
        ("Swell", 0.),
        ("Bite", 4.),
        ("Slew4", 2.),
    ] {
        let d = find(name);
        let params: Vec<_> = if name == "Bite" {
            vec![0.5, 1.]
        } else {
            vec![0.; d.params.len()]
        };
        for rate in RATES {
            let scale = rate as f64 / 44_100.;
            let analysis = if rate == 44_100 {
                0.
            } else {
                (scale * 24.).ceil()
            };
            let expected = match name {
                "BeziComp" | "BeziCompMono" => 2. * analysis + scale.ceil(),
                "SoftGate" | "SoftGateMono" | "Swell" if rate != 44_100 => analysis + scale.ceil(),
                "Slew4" | "Bite" => periods,
                _ => (periods * scale).ceil(),
            } as usize;
            assert_eq!(d.latency_at(rate as f64) as usize, expected);
            for single in [false, true] {
                let mut l = [0.; 256];
                l[14] = 0.25;
                let mut r = l.map(|v| -v);
                render_in_blocks(d, &params, single, rate as f64, 15, &mut l, &mut r);
                for (n, (x, y)) in l.into_iter().zip(r).enumerate() {
                    let want = if n == 14 + expected { 0.25 } else { 0. };
                    assert!(
                        (x - want).abs().max((y + want).abs()) < 1e-6,
                        "{name} at {rate} frame {n} returned {x} and {y}"
                    );
                }
            }
        }
    }
}

#[test]
fn detector_levels_follow_the_program_on_the_same_timeline() {
    // The 44.1 kHz reference values measure a 100 ms window following
    // 300 ms of quiet input or 200 ms of the louder chord. The fast Bezier
    // controls can clamp most of the chord to silence. Single tones alone
    // do not reveal a biased detector or a displaced gain envelope.
    let tones = [40., 170., 560., 1390., 3310., 6010., 9870., 15070.];
    let comp: &[f32] = &[0.57, 0.87, 1.];
    let gate = &[0.57, 0.87, 0.75];
    for (name, params, count, phase, loud, expected, tolerance) in [
        ("BeziCompMono", comp, 8, 1.621, true, -18.90249, 0.075),
        ("BeziComp", comp, 5, 0., true, -29.63903, 0.07),
        ("SoftGateMono", gate, 8, 2.763, false, -1.71894, 0.04),
        ("SoftGate", gate, 8, 0.4379, false, -0.91201, 0.05),
        ("Swell", comp, 5, 0., true, -30.95526, 0.005),
        // Clip Only rectifies intersample excess. Compare total power
        // since isolated fundamental bins can be close to a null.
        (
            "ADClip7",
            &[0.57, 0.87, 0.75, 0.],
            8,
            0.,
            true,
            9.0897,
            0.05,
        ),
        (
            "ADClip7",
            &[0.57, 0.87, 0.75, 0.75],
            8,
            0.,
            true,
            7.49495,
            0.19,
        ),
    ] {
        let d = find(name);
        for rate in RATES {
            let n = rate / 10;
            let lag = d.latency_at(rate as f64) as usize;
            let periods = if loud { 7 } else { 4 };
            let signal = |left: bool| {
                let chord: Vec<_> = (0..n)
                    .map(|i| {
                        tones[..count]
                            .iter()
                            .enumerate()
                            .map(|(j, &f)| {
                                let offset = if left {
                                    j as f64 * 0.714
                                } else {
                                    -(j as f64 + 1.) * 0.907
                                };
                                (TAU * f * i as f64 / rate as f64 + offset + phase).sin()
                            })
                            .sum::<f64>()
                            * (8. / count as f64).sqrt()
                    })
                    .collect();
                (0..periods * n + lag)
                    .map(|i| chord[i % n] * if loud && i >= 4 * n { 0.105 } else { 0.008 })
                    .collect::<Vec<_>>()
            };
            let mut l = signal(true);
            let mut r = signal(false);
            render_in_blocks(d, params, false, rate as f64, 193, &mut l, &mut r);
            let power = l[l.len() - n..].iter().map(|x| x * x).sum::<f64>() / n as f64;
            let reference: f64 = if loud { 0.21 } else { 0.016 };
            let db = 10. * (power / reference.powi(2)).log10();
            assert!(
                (db - expected).abs() < tolerance,
                "{name} at {rate} returned {db} dB"
            );
        }
    }
}

#[test]
fn gain_recovery_waits_for_the_physical_hold() {
    for name in ["curve", "curvemono", "Recurve"] {
        let mut fx = load_small(find(name));
        for rate in RATES {
            for process in [Vst3::process, Vst3::process_f32] {
                fx.reset();
                process(&mut fx, rate as f64, &[], &mut [32.], &mut [-32.]);
                let mut elapsed = 0;
                let release = loop {
                    let mut a = [0.01; 511];
                    let mut b = a;
                    process(&mut fx, rate as f64, &[], &mut a, &mut b);
                    if let Some(i) = a.iter().position(|x| x.abs() > 0.001) {
                        break elapsed + i;
                    }
                    elapsed += a.len();
                    assert!(elapsed < rate / 10, "{name} failed to recover at {rate}");
                };
                let seconds = release as f64 / rate as f64;
                assert!(
                    (0.046..0.047).contains(&seconds),
                    "{name} at {rate} released at {seconds} s"
                );
            }
        }
    }
}

#[test]
fn content_hiding_draws_repeat_at_the_same_time() {
    let mut fx = load_small(find("ContentHideD"));
    let mut reference = None;
    for rate in RATES {
        fx.reset();
        let mut events = Vec::new();
        let mut open = false;
        for start in (0..rate * 12).step_by(997) {
            let mut l = [1.; 997];
            let mut r = l;
            fx.process(rate as f64, &[], &mut l, &mut r);
            for (i, level) in l.into_iter().enumerate() {
                if (level > 0.5) != open {
                    open = !open;
                    events.push((start + i) as f64 / rate as f64);
                }
            }
        }
        assert!(events.len() >= 3);
        let first = reference.get_or_insert_with(|| events.clone());
        assert_eq!(events.len(), first.len());
        for (&actual, &expected) in events.iter().zip(first.iter()) {
            assert!(
                (actual - expected).abs() < 1. / 44_100.,
                "{rate} Hz gave {actual} vs {expected}"
            );
        }
    }
}

#[test]
fn a_later_peak_cannot_change_the_compression_before_it() {
    for name in ["Dynamics4", "Dynamics4Mono"] {
        let d = find(name);
        for single in [false, true] {
            for rate in [44_100., 96_000., 192_000.] {
                let render = |size| {
                    let mut l = [0.08; 1024];
                    l[900] = 0.99;
                    let mut r = l.map(|v| -v);
                    render_in_blocks(
                        d,
                        &[0.65, 0.81, 0., 0.4],
                        single,
                        rate,
                        size,
                        &mut l,
                        &mut r,
                    );
                    l
                };
                let one = render(1024);
                let split = render(127);
                for (i, (a, b)) in one.into_iter().zip(split).enumerate() {
                    assert!(
                        (a - b).abs() < 1e-7,
                        "{name} at {rate}, frame {i} gave {a} vs {b}"
                    );
                }
            }
        }
    }
}
