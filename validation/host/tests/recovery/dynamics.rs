use super::{check_formats, check_rates};
use airwindows_dsp::Metadata;

#[test]
fn compressors_release_both_polarities_and_retire_skipped_banks() {
    for name in ["ButterComp", "ButterComp2", "CStrip", "CStrip2"] {
        let rates: &[f64] = if name == "CStrip" {
            &[44_100., 192_000.]
        } else {
            &[44_100.]
        };
        check_rates(name, rates, |host| {
            if name == "CStrip" {
                compare_open_gate(host, 7, 0.59460354);
                strip_treble_cannot_bypass_a_closed_gate(host);
                if host.rate != 44_100. {
                    return;
                }
                host.reset();
            }
            match name {
                "CStrip" => {
                    super::filters::strip_crossovers(host);
                    super::filters::strip_output_after_cut(host);
                    sparse_compressor_switches(host);
                    host.reset();
                }
                "CStrip2" => {
                    super::filters::strip_output_after_cut(host);
                    super::filters::compressor_controls_the_eq_clock(host);
                    host.reset();
                }
                _ => {}
            }
            let d = host.desc;
            let mut on: Vec<_> = d.params.iter().map(|p| p.default).collect();
            for (param, value) in d.params.iter().zip(&mut on) {
                if matches!(param.name, "Compression" | "Compressor Speed") {
                    *value = 1.;
                }
            }
            assert!(d.params.iter().any(|p| p.name == "Compression"), "{name}");
            check_compression(d, &on, |controls, level, n| {
                let mut l = [-level; 1024];
                let mut r = [level; 1024];
                host.render(controls, &mut l[..n], &mut r[..n]);
                [l[0], r[0], l[1], r[1]]
            });
        });
    }
}

fn check_compression(
    d: &Metadata,
    on: &[f32],
    mut render: impl FnMut(&[f32], f64, usize) -> [f64; 4],
) {
    let name = d.name;
    let butter = name.starts_with("Butter");
    let fresh = render(on, 0.00125, 2);
    for _ in 0..if butter { 64 } else { 8 } {
        render(on, 0.25, 1024);
    }
    for _ in 0..if butter { 256 } else { 16 } {
        render(on, 0., 1024);
    }
    let after = render(on, 0.00125, 2);
    for (x, y) in after.into_iter().zip(fresh) {
        assert!((x - y).abs() < 1e-7, "{name} expected {y}, got {x}");
    }
    let mut slow = on.to_vec();
    if let Some(i) = d.params.iter().position(|p| p.name == "Compressor Speed") {
        slow[i] = 0.;
    }
    let uncharged = render(&slow, 0.125, 2);
    if butter {
        for _ in 0..64 {
            render(on, 0.25, 1024);
        }
        // Turning Compression down with a constant input should
        // release the previous reduction without a gain step.
        let mut off = on.to_vec();
        off[0] = 0.;
        let first = render(&off, 0.125, 1024);
        assert!(first[0].abs() < 0.1 && first[1].abs() < 0.1);
        for _ in 0..5 {
            render(&off, 0.125, 1024);
        }
        for x in render(&off, 0.125, 2) {
            assert!((x.abs() - 0.125).abs() < 1e-7, "{name} at zero {x}");
        }
    } else if name == "CStrip" {
        let mut closed = on.to_vec();
        closed[7] = 0.5; // Gate
        for _ in 0..16 {
            render(&closed, 0.25, 1024);
        }
        for _ in 0..48 {
            render(&closed, 0.001, 1024);
        }
        for (x, y) in render(on, 0.00125, 2).into_iter().zip(fresh) {
            assert!((x - y).abs() < 1e-7, "gate {x} vs {y}");
        }
    } else if name == "CStrip2" {
        let mut ringing = on.to_vec();
        ringing[5] = 0.01; // LowCap
        for _ in 0..128 {
            render(&ringing, 0.25, 1024);
        }
        for _ in 0..8 {
            for x in render(&ringing, 0., 1024) {
                assert!((1e-5..1e-4).contains(&x.abs()), "capacitor tail {x}");
            }
        }
    }
    // At minimum strip speed a hard overload still holds
    // substantial gain reduction after 32,768 quiet frames.
    for _ in 0..64 {
        render(&slow, 4., 1024);
    }
    for _ in 0..32 {
        render(&slow, 0., 1024);
    }
    let charged = render(&slow, 0.125, 2);
    for (x, y) in charged.into_iter().zip(uncharged) {
        assert!(x.abs() < y.abs() * 0.75, "{name} early release {x} vs {y}");
    }
}

#[test]
fn overheads_recovers_linked_gain_during_sustained_quiet_input() {
    check_formats("Overheads", |host| {
        // One side has a steady floor. The other receives one pulse
        // every 2,048 frames, below the detector threshold.
        let floor = 2.0_f64.powi(-24);
        host.render(&[1., 0., 1.], &mut [0.125], &mut [-0.125]);
        for block in 0..64 {
            let mut right = [0.; 1024];
            if block % 2 == 1 {
                right[1023] = -floor;
            }
            host.render(&[0.05, 0., 1.], &mut [floor; 1024], &mut right);
        }
        let delay = host.desc.latency_at(host.rate) as usize;
        let mut left = vec![0.00125; delay + 1];
        let mut right = vec![-0.00125; delay + 1];
        host.render(&[0.05, 0., 1.], &mut left, &mut right);
        for sample in [left[delay], right[delay]] {
            assert!(
                (sample.abs() - 0.00125031).abs() < 1e-7,
                "probe after quiet input {sample}"
            );
        }
        for compr in [0., 0.01, 0.05, 0.25, 0.5, 1.] {
            let level = if compr == 0. { 0.125 } else { 0.00125 };
            let params = [compr, 0., 1.];
            let mut probe = |prime_detector| {
                host.reset();
                // Start each impulse at exactly the same converter phase,
                // with only the initial gain reduction differing.
                let seed = if prime_detector { 0.125 } else { 0. };
                host.render(&[1., 0., 1.], &mut [seed], &mut [-seed]);
                for _ in 0..64 {
                    host.render(&params, &mut [0.; 1024], &mut [0.; 1024]);
                }
                let (mut l, mut r) = (vec![0.; delay + 1], vec![0.; delay + 1]);
                l[0] = level;
                r[0] = -level;
                host.render(&params, &mut l, &mut r);
                [l[delay], r[delay]]
            };
            let fresh = probe(false);
            let after = probe(true);
            for (before, now) in fresh.into_iter().zip(after) {
                assert!(
                    (before - now).abs() < 1e-7,
                    "Compr {compr}, {before} vs {now}"
                );
            }
        }
        host.reset();
        host.render(&[1., 0., 1.], &mut [0.125], &mut [-0.125]);
        for _ in 0..4 {
            host.render(&[0., 0., 1.], &mut [0.125; 1024], &mut [-0.125; 1024]);
        }
        let mut l = [0.125];
        host.render(&[0., 0., 1.], &mut l, &mut [-0.125]);
        assert!((l[0] - 0.125).abs() < 1e-7);
    });
}

#[test]
fn turning_smooth_down_releases_the_whole_cascade() {
    super::check_formats("Smooth", |host| {
        for amount in [0., 0.001] {
            for level in [0., 0.125] {
                host.reset();
                let mut l = std::array::from_fn::<_, 1024, _>(|i| {
                    // Adjacent design samples alternate between a zero
                    // crossing and +/- pi/48. The first stage should
                    // approach zero gain at either session rate.
                    let angle = std::f64::consts::TAU * 11025. * i as f64 / host.rate;
                    angle.sin() * std::f64::consts::PI / 48.
                });
                host.render(&[1., 1., 1.], &mut l, &mut [0.; 1024]);
                assert!(l[896..].iter().all(|x| x.abs() < 0.001));
                let params = [amount, 1., 1.];
                for _ in 0..32 {
                    host.render(&params, &mut [level; 1024], &mut [-level; 1024]);
                }
                let lag = host.desc.latency_at(host.rate) as usize;
                let mut left = [0.125; 1024];
                let mut right = [-0.125; 1024];
                host.render(&params, &mut left, &mut right);
                assert!((left[lag] - 0.125).abs() < 1e-6);
                assert!((right[lag] + 0.125).abs() < 1e-6);
            }
        }
    });
}

#[test]
fn curve_and_recurve_recover_after_a_single_overload() {
    for (name, overload, expected) in [
        ("curve", 2., 0.03125),
        ("curvemono", 4., 0.03125),
        ("Recurve", 1.1, 0.0625),
    ] {
        check_formats(name, |host| {
            for interrupt in [false, true] {
                host.reset();
                host.render(&[], &mut [overload], &mut [overload]);
                if interrupt {
                    let gap = (2052. * host.rate / 44100.).ceil() as usize;
                    super::constant(host, &[], 0., gap);
                    host.render(&[], &mut [0.6], &mut [0.]);
                }
                let blocks = (8. * host.rate / 44100.).ceil() as usize;
                for block in 0..blocks {
                    let mut left = [0.03125; 1024];
                    let mut right = [-0.03125; 1024];
                    host.render(&[], &mut left, &mut right);
                    if block == 0 && !interrupt {
                        assert!(left[0] < 0.001);
                    }
                    if block + 1 == blocks {
                        assert!((left[1023] - expected).abs() < 1e-6, "{name} left");
                        assert!((right[1023] + expected).abs() < 1e-6, "{name} right");
                    }
                }
            }
        });
    }
}

#[test]
fn logical4_does_not_boost_silence_or_remember_the_last_sign() {
    check_formats("Logical4", |host| {
        for (ratio, speed) in [(0.4, 0.2), (0.7, 0.2), (1., 0.)] {
            let controls = [0.2, ratio, speed, 0.5, 1.];
            for _ in 0..16 {
                host.render(&controls, &mut [-0.75; 1024], &mut [-0.75; 1024]);
            }
            // Flush both causal conversion filters after the hard stop.
            let tail = 2 * host.desc.latency_at(host.rate) as usize;
            if tail > 0 {
                host.render(&controls, &mut [0.; 1024][..tail], &mut [0.; 1024][..tail]);
            }
            for _ in 0..16 {
                let mut l = [0.; 1024];
                let mut r = l;
                host.render(&controls, &mut l, &mut r);
                assert!(l.into_iter().chain(r).all(|x| x.abs() < 1e-5));
            }
            host.reset();
        }
        if host.rate == 44_100. {
            logical4_releases_between_sparse_ratio_changes(host);
            for controls in [[0.5, 0.4, 0.2, 0.5, 1.], [0.5, 1., 0., 0.5, 1.]] {
                let probe_outputs = [0., 0.75].map(|level| {
                    host.reset();
                    for i in 0..8 {
                        let mut l: [f64; 1024] = std::array::from_fn(|j| {
                            if (i * 1024 + j) % 31 == 0 {
                                -level
                            } else {
                                level
                            }
                        });
                        let mut r = l.map(|x| -x);
                        host.render(&controls, &mut l, &mut r);
                    }
                    for _ in 0..64 {
                        host.render(&controls, &mut [0.; 1024], &mut [0.; 1024]);
                    }
                    let mut l = [0.01];
                    let mut r = l;
                    host.render(&controls, &mut l, &mut r);
                    [l[0], r[0]]
                });
                for (reference, after_load) in probe_outputs[0].into_iter().zip(probe_outputs[1]) {
                    assert!(
                        reference > 0.005 && (after_load - reference).abs() < 1e-5,
                        "{controls:?}: unprimed {reference}, after 0.75 input {after_load}"
                    );
                }
            }
        }
    });
}

fn logical4_releases_between_sparse_ratio_changes(host: &mut super::Offline<'_>) {
    for (hi, lo) in [(0.7, 0.4), (1., 0.4), (1., 0.7)] {
        let on = [0.5, hi, 0.2, 0.5, 1.];
        let off = [0.5, lo, 0.2, 0.5, 1.];
        let [unprimed, loaded] = [0., 0.75].map(|level| {
            host.reset();
            for _ in 0..4 {
                host.render(&on, &mut [level; 1024], &mut [level; 1024]);
            }
            for _ in 0..64 {
                host.render(&off, &mut [0.; 1023], &mut [0.; 1023]);
                host.render(&on, &mut [0.], &mut [0.]);
            }
            let mut l = [0.01; 2];
            let mut r = l;
            host.render(&on, &mut l, &mut r);
            [l, r]
        });
        for (reference, after_load) in unprimed
            .into_iter()
            .flatten()
            .zip(loaded.into_iter().flatten())
        {
            assert!(
                reference > 0.005 && (reference - after_load).abs() < 1e-5,
                "Ratio {hi} to {lo}, unprimed {reference}, after 0.75 input {after_load}"
            );
        }
    }
}

#[test]
fn dynamics_opens_on_both_signs_and_releases_both_gain_lanes() {
    for name in ["Dynamics", "DynamicsMono"] {
        check_formats(name, |host| {
            let mut l = [0.044; 81];
            l[1] = 0.04;
            l[80] = -0.044;
            let mut r = l.map(|x| -x);
            host.render(&[0., 0.5, 0.5, 1.], &mut l, &mut r);
            assert!(
                l.iter().chain(&r).all(|v| v.abs() > 0.037),
                "{name} muted the initial signal"
            );
            let range = [1., 1., 0., 1.];
            let [unprimed, loaded] = [0., 0.75].map(|level| {
                host.reset();
                for _ in 0..64 {
                    host.render(&range, &mut [level; 1023], &mut [-level; 1023]);
                    let x = if level == 0. { 0. } else { -0.0002 };
                    host.render(&range, &mut [x], &mut [-x]);
                }
                for _ in 0..64 {
                    host.render(&range, &mut [0.; 1024], &mut [0.; 1024]);
                }
                let mut l = [0.005; 4];
                let mut r = l;
                host.render(&range, &mut l, &mut r);
                [l, r]
            });
            for (a, b) in unprimed
                .into_iter()
                .flatten()
                .zip(loaded.into_iter().flatten())
            {
                assert!(a > 0.004 && (a - b).abs() < 1e-6, "{name} {a} {b}");
            }
        });
    }
}

fn compare_open_gate(host: &mut super::Offline<'_>, gate: usize, value: f32) {
    let mut params: Vec<_> = host.desc.params.iter().map(|p| p.default).collect();
    let [open, gated] = [0., value].map(|setting| {
        host.reset();
        params[gate] = setting;
        let delay = host.desc.latency_at(host.rate) as usize;
        let half = if gate == 8 {
            (80. * host.rate / 44100.).round() as usize
        } else {
            80
        };
        let mut l = vec![0.044; half + delay + 1];
        l[half..].fill(-0.044);
        let mut r: Vec<_> = l.iter().map(|x| -x).collect();
        host.render(&params, &mut l, &mut r);
        [l[delay..].to_vec(), r[delay..].to_vec()]
    });
    assert!(open.iter().flatten().any(|x| x.abs() > 0.001));
    assert_eq!(open, gated, "{} lost part of the attack", host.desc.name);
}

#[test]
fn guitar_gates_keep_the_quiet_first_half_cycle() {
    for name in ["PointyGuitar", "PunchyGuitar"] {
        check_formats(name, |host| compare_open_gate(host, 8, 0.5));
    }
}

fn strip_treble_cannot_bypass_a_closed_gate(host: &mut super::Offline<'_>) {
    for first in [0.5, 1.] {
        host.reset();
        let mut params = [first, 0.5, 0.5, 1., 0.4, 0.4, 0., 1., 0., 0., 0., 0.5];
        host.render(&params, &mut [0.125], &mut [-0.125]);
        params[0] = 1.;
        let frames = 128 + host.desc.latency_at(host.rate) as usize;
        let mut l = vec![0.125; frames];
        let mut r = vec![-0.125; frames];
        host.render(&params, &mut l, &mut r);
        assert!(l.into_iter().chain(r).all(|v| v.abs() < 1e-7));
    }
}

fn sparse_compressor_switches(host: &mut super::Offline<'_>) {
    let mut on: Vec<_> = host.desc.params.iter().map(|p| p.default).collect();
    on[8] = 1.;
    on[9] = 1.;
    let mut off = on.clone();
    off[8] = 0.;
    let [reference, after_load] = [0.00125, 0.25].map(|level| {
        host.reset();
        for _ in 0..8 {
            host.render(&on, &mut [level; 1024], &mut [-level; 1024]);
        }
        // The clock advances every frame. Only one bank sees the lower level.
        for _ in 0..8192 {
            host.render(&off, &mut [0.00125], &mut [-0.00125]);
            host.render(&on, &mut [0.00125], &mut [-0.00125]);
        }
        let mut l = [0.00125; 4];
        let mut r = [-0.00125; 4];
        host.render(&on, &mut l, &mut r);
        [l, r]
    });
    for (actual, expected) in after_load
        .into_iter()
        .flatten()
        .zip(reference.into_iter().flatten())
    {
        assert!(
            expected.abs() > 0.001 && (actual - expected).abs() < 1e-7,
            "Compres return {actual}, reference {expected}"
        );
    }
}

#[test]
fn compresaturator_releases_only_after_the_last_detector_tap() {
    check_rates("Compresaturator", &[44_100., 176_400., 192_000.], |host| {
        let scale = host.rate / 44_100.;
        let physical = |ticks: usize| (ticks as f64 * scale).ceil() as usize;
        let drive = [1., 1., 0., 1., 1.];
        let normal = [0.5, 1., 0., 1., 1.];
        // Expand starts at 500 design samples and shrinks once per tick.
        // After 200 driven samples, 150 empty steps retire all 300 taps.
        for (input, clamp) in [
            (0., 1.),
            (1e-20, 1.),
            (0.25, 0.),
            (2.0_f64.powi(-17), 2.0_f32.powi(-100)),
        ] {
            let mut probe = |lead, gap: usize| {
                host.reset();
                let driven = physical(200);
                // The final drive sample can straddle the first quiet tick.
                let partial = usize::from(gap == 150 && scale.fract() > 0.);
                let gap = physical(200 + gap + partial) - driven;
                host.render(
                    &drive,
                    &mut [lead; 1024][..driven],
                    &mut [0.25; 1024][..driven],
                );
                let mut settings = normal;
                settings[1] = clamp;
                let mut left = [input; 1024];
                let mut right = [0.25; 1024];
                if clamp < 1. {
                    // Keep the same 149/150-tick gap. While Clamp glides
                    // down, silence the measured channel so the ramp
                    // cannot add taps. Exercise the live signal with
                    // Clamp down, then give its attack detector two quiet
                    // frames so the probe reads the full stored reduction.
                    let ramp = (host.rate * 0.002).ceil() as usize;
                    left[..ramp].fill(0.);
                    left[gap - 2..gap].fill(0.);
                    right[gap - 2..gap].fill(0.);
                }
                host.render(&settings, &mut left[..gap], &mut right[..gap]);
                let mut left = [0.125; 1024];
                let mut right = [0.25; 1024];
                host.render(&normal, &mut left, &mut right);
                [left, right]
            };
            let early = probe(0.125, 149)[0][0];
            assert!(
                (0.04..0.05).contains(&early),
                "input {input}, early gain {early}"
            );
            let clean = probe(0., 150);
            let recovered = probe(0.125, 150);
            assert!(recovered[0][1023] > 0.124);
            for (actual, expected) in recovered
                .into_iter()
                .flatten()
                .zip(clean.into_iter().flatten())
            {
                assert_eq!(actual, expected, "input {input}, Clamp {clamp}");
            }
        }

        // Real noise floors leave small positive contributions. They
        // must not sustain a much larger sum from the driven signal.
        for level in [1e-6, 0.001, 0.0099] {
            host.reset();
            host.render(
                &drive,
                &mut [0.125; 1024][..physical(200)],
                &mut [-0.125; 1024][..physical(200)],
            );
            let mut gap = physical(512);
            while gap > 0 {
                let count = gap.min(1024);
                host.render(
                    &normal,
                    &mut [level; 1024][..count],
                    &mut [-level; 1024][..count],
                );
                gap -= count;
            }
            for _ in 0..4 {
                let mut left = [0.125; 1024];
                let mut right = [-0.125; 1024];
                host.render(&normal, &mut left, &mut right);
                assert!(
                    left.into_iter()
                        .zip(right)
                        .all(|(l, r)| l > 0.124 && l < 0.126 && r < -0.124 && r > -0.126),
                    "after {level} floor"
                );
            }
        }

        host.reset();
        let mut muted = [0.25; 128];
        let mut right = [-0.25; 128];
        host.render(&[0.5, 1., 0., 0., 1.], &mut muted, &mut right);
        assert_eq!([muted, right], [[0.; 128]; 2]);

        // Exactly full scale saturates to the same magnitude as the
        // input. Those zero taps must not restart the detector.
        host.reset();
        for _ in 0..scale.ceil() as usize {
            host.render(&drive, &mut [0.; 1024], &mut [0.; 1024]);
        }
        // Aligned transitions exercise the exact reference samples.
        if scale.fract() == 0. {
            let tone = physical(10);
            let clip = physical(25);
            host.render(&drive, &mut [0.125; 64][..tone], &mut [-0.125; 64][..tone]);
            host.render(&drive, &mut [1.; 128][..clip], &mut [-1.; 128][..clip]);
            let mut probe = [0.25];
            host.render(&drive, &mut probe, &mut [-0.25]);
            assert!(
                (probe[0] - 0.588207).abs() < 1e-6,
                "after clipping {}",
                probe[0]
            );
        }

        // A driven detector can also retain denormal guard values. Their
        // removal later in a loud signal must not change its gain.
        let mut resumed = |lead| {
            host.reset();
            let driven = physical(200);
            // A fractional final drive sample straddles the first quiet
            // detector tick. Include that partial interval before counting.
            let gap = physical(350 + usize::from(scale.fract() > 0.)) - driven;
            host.render(
                &drive,
                &mut [lead; 1024][..driven],
                &mut [0.25; 1024][..driven],
            );
            host.render(&drive, &mut [0.; 1024][..gap], &mut [0.; 1024][..gap]);
            let mut tone: Vec<_> = (0..32768)
                .map(|i| 2.5 * (f64::from(i) * std::f64::consts::TAU * 220. / host.rate).sin())
                .collect();
            for chunk in tone.chunks_mut(1024) {
                host.render(&drive, chunk, &mut [0.; 1024]);
            }
            tone
        };
        let clean = resumed(0.);
        for (i, (x, y)) in resumed(0.125).into_iter().zip(clean).enumerate() {
            assert_eq!(x, y, "resumed sample {i}");
        }
    });
}
