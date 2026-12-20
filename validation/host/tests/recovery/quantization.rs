use super::{Offline, check_formats};

#[test]
fn monitoring3_releases_a_saturated_code() {
    check_formats("Monitoring3", |host| {
        for (mode, overload) in [(0., 256.125), (0., 512.), (0.09, 131072.)] {
            host.reset();
            for block in 0..65 {
                let mut l = [0.; 1024];
                if block == 0 {
                    l[0] = overload;
                }
                let mut r = l.map(|x| -x);
                host.render(&[mode], &mut l, &mut r);
                if block == 0 {
                    assert!(l[0] > 255. && r[0] < -255.);
                } else if block == 64 {
                    assert!(l.into_iter().chain(r).all(|x| x.abs() < 0.0001));
                }
            }
        }
        check_monitor_outputs(host);
        out16_cannot_amplify_an_old_24_bit_correction(host);
        for (mode, steps) in [(0., 8388608.), (0.09, 32768.)] {
            sustained_tone(host, mode, steps);
        }
    });
}

#[test]
fn dither_float_keeps_the_top_float() {
    check_formats("DitherFloat", |host| {
        let top = f64::from(f32::MAX);
        let mut l = [top - 9. * 2_f64.powi(100); 129];
        let mut r = [-top; 129];
        host.render(&[0., 1.], &mut l, &mut r);
        assert!(
            l.into_iter()
                .all(|x| x >= f64::from(f32::MAX.next_down()) && x <= top)
        );
        assert!(r.into_iter().all(|x| x < -0.99999 * top));
    });
}

#[test]
fn slope_dithers_release_the_last_step_without_muting_the_active_channel() {
    for (name, params) in [("Dark", &[0., 0.75][..]), ("Beam", &[0., 0.5, 0.75][..])] {
        check_formats(name, |host| {
            check_coarse_silence(host, params);
            let hold = (2048. * host.rate / 44100.) as usize;
            check_quiet_input(host, params, -1e-6, hold.div_ceil(1024));
            resolution_changes(host, params);
            let mut active = Vec::new();
            for impulse_amplitude in [0., 0.125] {
                host.reset();
                for block in 0..hold.div_ceil(257) + 8 {
                    let mut l = [0.; 257];
                    let mut r: [f64; 257] =
                        std::array::from_fn(|i| if (block + i) % 2 == 0 { 0.375 } else { -0.25 });
                    if block == 0 {
                        l[0] = impulse_amplitude;
                    }
                    host.render(params, &mut l, &mut r);
                    if block == 0 {
                        assert_eq!(l[0], impulse_amplitude);
                    }
                    let first = (1 + hold).saturating_sub(block * 257).min(l.len());
                    assert!(l[first..].iter().all(|x| *x == 0.));
                    if impulse_amplitude == 0. {
                        active.push(r);
                    } else {
                        assert_eq!(r, active[block]);
                    }
                }
            }
        });
    }
}

fn check_quiet_input(host: &mut Offline<'_>, params: &[f32], floor: f64, settle_blocks: usize) {
    host.reset();
    host.render(params, &mut [-0.125; 1024], &mut [0.125; 1024]);
    for block in 0..settle_blocks + 2 {
        let mut l = [floor; 1024];
        let mut r = [-floor; 1024];
        host.render(params, &mut l, &mut r);
        if block >= settle_blocks {
            assert!(
                l.into_iter().chain(r).all(|x| x == 0.),
                "{} {} Hz keeps a step at {floor}",
                host.desc.name,
                host.rate
            );
        }
    }
}

fn resolution_changes(host: &mut Offline<'_>, params: &[f32]) {
    let controls = |[quant, derez]: [f32; 2]| {
        let mut values = params.to_vec();
        values[0] = quant;
        *values.last_mut().expect("DeRez is the final control") = derez;
        values
    };
    let hd_step = 1. / 8_388_608.;
    for (before, after, signal, n, steady) in [
        ([1., 0.], [0., 0.], hd_step, 1024, hd_step),
        ([0., 0.], [0., 0.75], 1. / 8192., 1024, 1. / 8192.),
        ([1., 0.], [1., 1.], hd_step, 1, 0.),
        // Below eight steps both divisors are identical. Only the
        // quantizer's input multiplier changes.
        ([0., 0.75], [0., 1.], 0.125, 1024, 1. / 8192.),
    ] {
        host.reset();
        let fine = controls(before);
        let reduced = controls(after);
        let mut left = [signal; 1024];
        let mut right = [-signal; 1024];
        host.render(&fine, &mut left[..n], &mut right[..n]);
        assert!(left[0] > 0.);
        for _ in 0..4 {
            left.fill(steady);
            right.fill(-steady);
            host.render(&reduced, &mut left, &mut right);
            assert!(
                left.into_iter().chain(right).all(|x| x == 0.),
                "{} {} Hz retained a code going from {before:?} to {after:?}",
                host.desc.name,
                host.rate
            );
        }
    }
}

#[test]
fn channel5_cannot_retain_the_previous_rounding_error_when_muted() {
    check_formats("Channel5", |host| {
        for level in [0., 1.] {
            host.reset();
            for block in 0..128 {
                let mut l: [f64; 1024] = std::array::from_fn(|i| {
                    if block >= 64 {
                        0.
                    } else if i % 4 < 2 {
                        1.
                    } else {
                        -1.
                    }
                });
                let mut r = l.map(|x| -x);
                host.render(
                    &[0., 0., if block >= 64 { level } else { 1. }],
                    &mut l,
                    &mut r,
                );
                if block >= 64 && level == 0. {
                    // The output ramp and synthesis filter finish with
                    // the pre-mute material. A rounding residual must
                    // never survive beyond that finite interval.
                    let first = if block == 64 {
                        2 * host.desc.latency_at(host.rate) as usize + (0.002 * host.rate) as usize
                    } else {
                        0
                    };
                    assert!(first < l.len());
                    assert!(l[first..].iter().chain(&r[first..]).all(|&x| x == 0.));
                } else if block == 127 {
                    assert!(l.into_iter().chain(r).all(|x| x.abs() < 1e-7));
                }
            }
        }
    });
}

fn out16_cannot_amplify_an_old_24_bit_correction(host: &mut Offline<'_>) {
    host.reset();
    let wave = [1., 0.5, -0.5, -1., -0.5, 0.5];
    for _ in 0..256 {
        let mut left: [f64; 96] = std::array::from_fn(|i| wave[i % 6] / 32.);
        host.render(&[0.], &mut left, &mut [0.; 96]);
    }
    let mut left = [0.; 1024];
    let mut right = left;
    host.render(&[0.09], &mut left, &mut right);
    assert_eq!(left, [0.; 1024]);
    assert_eq!(right, [0.; 1024]);
}

#[test]
fn righteous4_discards_clipping_error_during_float_output() {
    check_formats("Righteous4", |host| {
        for (depth, step) in [(0., 1. / 32768.), (0.5, 1. / 8388608.)] {
            host.reset();
            // Excite both sides of the clipper across its physical memory.
            let width = (host.rate / 44100.).ceil() as usize;
            let mut l = vec![0.875; 3 * width];
            l[..width].fill(-0.875);
            host.render(&[1., depth], &mut l, &mut vec![0.; 3 * width]);
            assert!(l[2 * width] > 0.6, "{} Hz, {l:?}", host.rate);
            for _ in 0..64 {
                host.render(&[1., 1.], &mut [0.; 1024], &mut [0.; 1024]);
            }
            let mut l = [0.; 1024];
            let mut r = l;
            host.render(&[1., depth], &mut l, &mut r);
            assert!(l.into_iter().chain(r).all(|x| x.abs() <= step));
        }
    });
}

fn sustained_tone(host: &mut Offline<'_>, mode: f32, steps: f64) {
    // Exactly repeatable at both host precisions. The asymmetric
    // rounding choices always occur on the same phase of the shaper.
    let wave = [1., 0.5, -0.5, -1., -0.5, 0.5];
    let limit = 18.; // 17 reference steps plus one rounding decision at every rate.
    for amplitude in [1. / 32., 1., 2.] {
        host.reset();
        for block in 0..260 {
            let input: [f64; 768] = std::array::from_fn(|i| {
                if block < 256 {
                    wave[i % 6] * amplitude
                } else {
                    0.
                }
            });
            let mut l = input;
            let mut r = input.map(|x| -x);
            host.render(&[mode], &mut l, &mut r);
            for i in 0..l.len() {
                assert!((l[i] - input[i]).abs() * steps <= limit);
                assert!((r[i] + input[i]).abs() * steps <= limit);
            }
            if block == 259 {
                assert!(l.into_iter().chain(r).all(|x| x == 0.));
            }
        }
    }
}

#[test]
fn mastering_releases_its_previous_dither() {
    for name in ["Mastering", "Mastering2", "MasteringMono"] {
        check_formats(name, |host| {
            let mut params = [0., 0., 0.5, 0.5, 0.5, 0.5, 0.];
            let params = &mut params[usize::from(name != "Mastering2")..];
            check_dark_after_drive(host, params);
            // Reverse polarity after the drive. Allow the tone filters
            // to settle before counting the final 24-bit output steps.
            check_quiet_input(host, params, 5.5e-8, 8);
            for mode in [0., 0.25, 0.8] {
                host.reset();
                let wave = [1., 0.5, -0.5, -1., -0.5, 0.5];
                for block in 0..265 {
                    // Check that Dark can release a negative impulse,
                    // and that NJAD cannot round an idle guard up to DC.
                    let mut l = [0.; 768];
                    if mode == 0.25 && block < 256 {
                        l = std::array::from_fn(|i| {
                            // The original six-frame cosine denotes 7350 Hz.
                            let t = (block * l.len() + i) as f64 / host.rate;
                            if host.rate == 44100. {
                                wave[i % 6] / 32.
                            } else {
                                (std::f64::consts::TAU * 7350. * t).cos() / 32.
                            }
                        });
                    } else if block == 0 && mode == 0. {
                        l[0] = -0.125;
                    }
                    *params.last_mut().unwrap() = if (256..260).contains(&block) {
                        1.
                    } else {
                        mode
                    };
                    let mut r = l;
                    host.render(params, &mut l, &mut r);
                    if block == 0 && mode != 0. {
                        if mode == 0.25 {
                            assert!(l.iter().any(|x| x.abs() > 0.02));
                        } else {
                            assert_eq!(l, [0.; 768]);
                        }
                    }
                    if (block == 255 && mode != 0.25)
                        || block > 260
                        || (block == 260 && mode == 0.25)
                    {
                        assert!(
                            l.into_iter().chain(r).all(|x| x == 0.),
                            "{name}, mode {mode}, block {block}"
                        );
                    }
                }
            }
        });
    }
}

fn check_dark_after_drive(host: &mut Offline<'_>, params: &[f32]) {
    host.reset();
    let mut controls = params.to_vec();
    let drive = controls.len() - 2;
    let dither = drive + 1;
    controls[drive] = 1.;
    controls[dither] = 1.;
    host.render(&controls, &mut [0.; 9], &mut [0.; 9]);
    controls[dither] = 0.;
    for block in 0..16 {
        let mut l = [0.; 1024];
        if block == 0 {
            // A single high-rate sample is attenuated by the input
            // low-pass. Keep the design impulse duration and level.
            l[..(host.rate / 44100.).round() as usize].fill(-0.125);
        }
        let mut r = l;
        host.render(&controls, &mut l, &mut r);
        if block == 0 {
            assert!(l.iter().any(|x| *x < -0.1));
        } else if block >= 8 {
            assert!(
                l.into_iter().chain(r).all(|x| x == 0.),
                "{}",
                host.desc.name
            );
        }
    }
}

#[test]
fn rounding_an_exact_code_does_not_add_a_step() {
    for (name, modes) in [
        ("StudioTan", [0.4, 1.]),
        ("Monitoring", [0., 0.09]),
        ("Monitoring2", [0., 0.09]),
    ] {
        check_formats(name, |host| {
            if name != "StudioTan" {
                check_monitor_outputs(host);
            }
            if name == "Monitoring2" {
                for mode in modes {
                    check_quiet_input(
                        host,
                        &[mode],
                        5.5e-8,
                        (2. * host.rate / 44100.).ceil() as usize,
                    );
                }
            }
            for mode in modes {
                host.reset();
                let final_block = if name == "Monitoring2" {
                    3 + (4. * host.rate / 44100.).ceil() as usize
                } else {
                    7
                };
                for i in 0..=final_block {
                    let mut l = [0.; 512];
                    let mut r = l;
                    if i == 1 {
                        l[0] = -0.125;
                    }
                    host.render(&[mode], &mut l, &mut r);
                    assert_eq!(r, [0.; 512], "{name}");
                    if i == 1 {
                        assert!(l.iter().any(|x| *x < -0.124));
                    }
                    if i == 0 || i == final_block {
                        assert_eq!(l, [0.; 512], "{name}");
                    }
                }
            }
        });
    }
}

fn check_monitor_outputs(host: &mut Offline<'_>) {
    // Subs boosts low-level noise, and V Trick reverses one channel.
    for mode in [0.25, 1.] {
        host.reset();
        for _ in 0..16 {
            let mut l = [0.; 1024];
            let mut r = l;
            host.render(&[mode], &mut l, &mut r);
            assert!(
                l.into_iter().chain(r).all(|x| x == 0.),
                "{} mode {mode}",
                host.desc.name
            );
        }
    }
    for (mode, left_muted) in [(0.56, true), (0.62, false)] {
        host.reset();
        for _ in 0..32 {
            let mut l: [f64; 768] =
                std::array::from_fn(|i| [1., 0.5, -0.5, -1., -0.5, 0.5][i % 6] / 32.);
            let mut r = l;
            host.render(&[0.], &mut l, &mut r);
        }
        let mut l = [0.25; 512];
        let mut r = l;
        host.render(&[mode], &mut l, &mut r);
        let (muted, active) = if left_muted { (l, r) } else { (r, l) };
        let stop = (host.rate * 0.002).ceil() as usize;
        assert!(muted[0] > 0.24);
        assert!(
            muted[..=stop]
                .windows(2)
                .all(|w| (w[1] - w[0]).abs() < 0.003)
        );
        assert!(muted[stop..].iter().all(|&v| v == 0.));
        assert!(active.iter().any(|x| x.abs() > 0.01));
    }
}

fn check_coarse_silence(host: &mut Offline<'_>, params: &[f32]) {
    let mut seed = 12345;
    for kind in 0..3 {
        host.reset();
        for _ in 0..8 {
            let mut l: [f64; 512] = std::array::from_fn(|_| match kind {
                0 => 0.,
                1 => -1e-20,
                _ => {
                    airwindows_dsp::noise::xorshift(&mut seed);
                    airwindows_dsp::noise::denormal(0., seed)
                }
            });
            let mut r = l;
            host.render(params, &mut l, &mut r);
            assert!(
                l.into_iter().chain(r).all(|x| x == 0.),
                "{} amplified silence {kind}",
                host.desc.name
            );
        }
        let mut l = [0.125; 7];
        host.render(params, &mut l, &mut [0.; 7]);
        let delay = host.desc.latency_at(host.rate) as usize;
        assert!(l[..delay].iter().all(|x| *x == 0.));
        assert!(l[delay + 1] > 0.);
    }
}

#[test]
fn coarse_quantization_does_not_sustain_input_guard_noise() {
    for name in ["RawGlitters", "RawTimbers", "NotJustAnotherDither"] {
        check_formats(name, |host| check_coarse_silence(host, &[0., 0.75]));
    }
}
