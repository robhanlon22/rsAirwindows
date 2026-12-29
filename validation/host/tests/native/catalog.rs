//! Native lifecycle checks and signal regressions.
use super::{find, load, load_small};
use airwindows_catalog::CATALOG;
use airwindows_dsp::Metadata;
use std::panic::catch_unwind;

fn exercise(d: &Metadata, rate: f64, blocks: usize, single: bool) {
    let mut effect = load_small(d);
    let mut random = 1973u32;
    let mut draw = || {
        random = random.wrapping_mul(1664525).wrapping_add(1013904223);
        f64::from(random) / f64::from(u32::MAX)
    };
    let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
    for block in 0..blocks {
        match block {
            0 => {}
            1 => params.fill(1.0),
            2 => params.fill(0.0),
            3 => params.fill(0.5),
            _ => {
                for x in &mut params {
                    *x = draw() as f32;
                }
            }
        }
        let len = match block % 7 {
            0 => 1,
            4 => 13,
            6 => 1024,
            _ => 257,
        };
        let mut left: Vec<_> = (0..len).map(|_| draw() * 2.0 - 1.0).collect();
        let mut right: Vec<_> = (0..len).map(|_| draw() - 0.5).collect();
        if block % 6 == 3 {
            right.fill(0.0);
        }
        if single {
            effect.process_f32(rate, &params, &mut left, &mut right);
        } else {
            effect.process(rate, &params, &mut left, &mut right);
        }
        for (pos, x) in left.iter().chain(&right).enumerate() {
            assert!(
                x.is_finite() && (*x as f32).is_finite(),
                "{} {rate} block {block} sample {pos} produced {x} with {params:?}",
                d.name
            );
        }
    }
}

#[test]
fn controls_and_rate_extremes() {
    let mut errors = vec![];
    let blocks = std::env::var("STRESS_BLOCKS").map_or(8, |v| {
        v.parse::<std::num::NonZeroUsize>()
            .expect("STRESS_BLOCKS must be a positive integer")
            .get()
    });
    for d in CATALOG {
        for rate in [44100., 48000., 88200., 96000., 176400., 192000.] {
            for single in [true, false] {
                if catch_unwind(|| exercise(d, rate, blocks, single)).is_err() {
                    errors.push((d.name, rate));
                    eprintln!("failed {} at {rate} single={single}", d.name);
                    break;
                }
            }
        }
    }
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn reset_restores_first_block_for_both_precisions() {
    for d in CATALOG {
        let params: Vec<_> = d.params.iter().map(|p| p.default).collect();
        let mut effect = load_small(d);
        for single in [true, false] {
            let mut render = || {
                effect.reset();
                let mut left = [0.123; 257];
                let mut right = [-0.456; 257];
                if single {
                    effect.process_f32(48000., &params, &mut left, &mut right);
                } else {
                    effect.process(48000., &params, &mut left, &mut right);
                }
                (left, right)
            };
            assert_eq!(render(), render(), "{}", d.name);
        }
    }
}

#[test]
fn subtight_survives_sustained_automation() {
    for single in [false, true] {
        exercise(find("SubTight"), 44100.0, 128, single);
    }
}

#[test]
fn compresaturator_left_detector_is_independent() {
    let d = find("Compresaturator");
    let render = |right: f64| {
        let mut fx = load(d);
        let mut left = vec![0.75; 8192];
        let mut right = vec![right; 8192];
        fx.process_f32(48000., &[1., 1., 0.75, 1., 1.], &mut left, &mut right);
        left
    };
    assert_eq!(render(0.05), render(1.0));
}

#[test]
fn aver_matrix_preserves_dc_at_maximum_depth_and_cancels_inverted_dc() {
    let d = find("AverMatrix");
    for (amount, expected) in [(1., 0.25), (0., 0.)] {
        let mut fx = load(d);
        let mut left = [0.25; 256];
        let mut right = [-0.25; 256];
        fx.process(44100., &[1., 1., amount], &mut left, &mut right);
        assert!((left[255] - expected).abs() < 1e-12);
        assert!((right[255] + expected).abs() < 1e-12);
    }
}

#[test]
fn console_x3_compression_stays_quiet_on_startup() {
    for name in ["ConsoleX3", "ConsoleX3Mono"] {
        let d = find(name);
        let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
        for wet in [0.0, 1.0] {
            params[8] = 0.5;
            params[11] = wet;
            let mut fx = load(d);
            let mut left = [0.0; 2048];
            let mut right = left;
            fx.process_f32(48000., &params, &mut left, &mut right);
            assert!(
                left.iter().chain(&right).all(|v| v.abs() < 1e-5),
                "{name} wet={wet}"
            );
        }
    }
}

#[test]
fn sample_delay_range_and_subsample_interpolation_at_high_rates() {
    // SampleDelay's fine control counts host samples. SampleUndelay
    // instead aligns its two weights to a time-calibrated grid.
    for rate in [
        44100., 47952.048, 48000., 48001., 70000.5, 88200., 96000., 176400., 191999., 191999.999,
        192000.,
    ] {
        for (name, fine) in [("SampleDelay", 10.), ("SampleUndelay", 100.)] {
            let d = find(name);
            let mut fx = load(d);
            let base = 4410. + fine;
            let mut want = vec![0.; 20_000];
            for (offset, weight) in [(base, 0.75), (base + 1., 0.25)] {
                let age = if name == "SampleDelay" {
                    (rate / 10_f64).floor() + (offset - 4410.)
                } else {
                    f64::from(d.latency_at(rate)) + (offset - 2205.) * rate / 44100.
                };
                if age.fract() == 0. {
                    want[age as usize] += weight;
                    continue;
                }
                // Independent cardinal sine product, without the processor's
                // recurrence or cached basis. Match both DC gain and time.
                let (radius, hz) = if rate < 70000. {
                    (12, 1625.)
                } else {
                    (3, 6400.)
                };
                let omega = std::f64::consts::PI * hz / rate;
                let start = age as usize - radius;
                let indices = start..=start + 2 * radius;
                let mut moment = 0.;
                for j in indices.clone() {
                    let mut v = weight;
                    for k in indices.clone() {
                        if j != k {
                            v *= ((age - k as f64) * omega).sin()
                                / ((j as f64 - k as f64) * omega).sin();
                        }
                    }
                    moment += v * (j - start) as f64;
                    want[j] += v;
                }
                let correction = (weight * (age - start as f64) - moment) / 32.;
                for (j, w) in [-1., -4., -5., 0., 5., 4., 1.].into_iter().enumerate() {
                    want[start + radius - 3 + j] += correction * w;
                }
            }
            let tail = d.tail_at(rate).unwrap() as usize;
            assert!(
                want[tail + 1..].iter().all(|&x| x == 0.),
                "{name} tail at {rate}"
            );
            for render in [
                airwindows_host::Vst3::process,
                airwindows_host::Vst3::process_f32,
            ] {
                fx.reset();
                let mut l = vec![0.; want.len()];
                let mut r = l.clone();
                l[0] = 1.;
                r[0] = -1.;
                for (a, b) in l.chunks_mut(257).zip(r.chunks_mut(257)) {
                    render(&mut fx, rate, &[1., 1., 0.25, 1.], a, b);
                }
                for (i, ((&x, &y), &expected)) in l.iter().zip(&r).zip(&want).enumerate() {
                    assert!(
                        (x - expected).abs() < 1e-6 && (y + expected).abs() < 1e-6,
                        "{name} {rate} sample {i}"
                    );
                }
            }
        }
    }
}

#[test]
fn long_automation_keeps_feedback_and_envelopes_finite() {
    for single in [false, true] {
        exercise(find("Infinity"), 88200.0, 3200, single);
    }
    for (name, rates) in [
        ("VariMu", &[176400.0, 192000.0][..]),
        ("Infinity2", &[44100.0, 48000.0][..]),
        ("kCathedral3", &[44100.0, 48000.0, 88200.0, 96000.0][..]),
    ] {
        for &rate in rates {
            for single in [false, true] {
                exercise(find(name), rate, 512, single);
            }
        }
    }
}

#[test]
fn hard_pan_cannot_turn_a_muted_channel_into_gain() {
    // Reciprocal attenuation at very small positive positions exceeds i32::MAX.
    for pan in [0.0, 1.0e-12, 1.0e-9] {
        let mut left = [0.25];
        let mut right = [0.5];
        load(find("BitShiftPan")).process(44100.0, &[0.0, pan], &mut left, &mut right);
        assert_eq!([left[0], right[0]], [0.0, 0.0], "pan {pan}");
    }
}

#[test]
fn subnormal_inputs_match_silence_before_quantization() {
    for name in ["DeRez", "DeRez2", "Pockey", "DitherMeDiskers"] {
        let desc = find(name);
        let params = vec![0.5; desc.params.len()];
        for single in [false, true] {
            let render = |input: f64| {
                let mut effect = load(desc);
                let mut left = [input; 1024];
                let mut right = [-input; 1024];
                if single {
                    effect.process_f32(44100., &params, &mut left, &mut right);
                } else {
                    effect.process(44100., &params, &mut left, &mut right);
                }
                (left, right)
            };
            let subnormal = if single {
                f64::from(f32::from_bits(1))
            } else {
                f64::from_bits(1)
            };
            let (silent_l, silent_r) = render(0.);
            let (tiny_l, tiny_r) = render(subnormal);
            for (dry, tiny) in silent_l
                .iter()
                .chain(&silent_r)
                .zip(tiny_l.iter().chain(&tiny_r))
            {
                assert_eq!(
                    dry.to_bits(),
                    tiny.to_bits(),
                    "{name} single={single} produced {tiny} instead of {dry}"
                );
            }
        }
    }
}

// On Darwin the late-loaded image can have no thread-local key left.
// Two instances entering a blocking Rust queue at that point aborted in
// _tlv_bootstrap_error. Retain the other modules while racing activation.
#[cfg(target_os = "macos")]
#[test]
fn concurrent_activation_after_loading_the_catalog() {
    let d = find("ToTape8");
    let _others: Vec<_> = CATALOG
        .iter()
        .filter(|other| other.name != d.name)
        .map(load_small)
        .collect();
    let parameters: Vec<_> = d.params.iter().map(|p| p.default).collect();
    let ready = std::sync::Barrier::new(8);
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    let opened = super::Vst3::with_capacity(d, 1024);
                    ready.wait();
                    let mut effect = opened.unwrap();
                    let mut left = [0.25; 128];
                    let mut right = [-0.125; 128];
                    effect.process(48000., &parameters, &mut left, &mut right);
                    (left, right)
                })
            })
            .collect();
        let rendered: Vec<_> = workers.into_iter().map(|job| job.join().unwrap()).collect();
        assert!(rendered.windows(2).all(|pair| pair[0] == pair[1]));
    });
}

// A second module can still be rendering through the same 44.1 kHz
// conversion bank when the host unloads the one that built it.
#[cfg(target_os = "macos")]
#[test]
fn conversion_survives_unloading_the_first_module() {
    let first = find("Acceleration");
    let second = find("Air");
    let defaults = |d: &Metadata| d.params.iter().map(|p| p.default).collect::<Vec<_>>();
    let p = defaults(first);
    let mut q = defaults(second);
    q[0] = 0.75;
    for rate in [48000., 96000., 192000., 50000.] {
        let render = |unload| {
            let mut owner = load_small(first);
            owner.process(rate, &p, &mut [0.3; 128], &mut [-0.1; 128]);
            let mut survivor = load_small(second);
            let mut left = std::array::from_fn::<_, 1024, _>(|n| (n as f64 * 0.041).sin());
            let mut right = left.map(|v| v * -0.25);
            survivor.process(rate, &q, &mut left[..301], &mut right[..301]);
            if unload {
                drop(owner);
            }
            survivor.process(rate, &q, &mut left[301..], &mut right[301..]);
            assert!(left[640..].iter().any(|v| v.abs() > 0.1));
            [left.map(f64::to_bits), right.map(f64::to_bits)]
        };
        assert_eq!(render(true), render(false), "{rate} Hz");
    }
}
