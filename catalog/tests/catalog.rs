//! Catalog invariants, lifecycle checks and signal regressions.
#![forbid(unsafe_code)]
use airwindows_catalog::{CATALOG, MODULES};
use airwindows_dsp::Descriptor;
use std::{collections::HashSet, panic::catch_unwind};

#[test]
fn plugin_names_are_unambiguous_with_and_without_the_prefix() {
    let mut names = HashSet::new();
    for d in CATALOG {
        let plugin = d.plugin_name();
        assert_eq!(plugin, format!("rs{}", d.name));
        assert!(d.matches_name(d.name) && d.matches_name(&plugin));
        assert!(names.insert(d.name.to_owned()), "{}", d.name);
        assert!(names.insert(plugin), "{}", d.name);
    }
}

#[test]
fn crate_directories_match_the_packaged_effects_in_order() {
    assert_eq!(MODULES.len(), CATALOG.len());
    for (module, desc) in MODULES.iter().zip(CATALOG) {
        assert_eq!(
            module.replace('_', ""),
            desc.name.to_ascii_lowercase(),
            "{module}"
        );
    }
}

#[test]
fn every_plugin_crate_is_registered() -> std::io::Result<()> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../plugins");
    let mut expected: HashSet<_> = MODULES.iter().copied().collect();
    for entry in std::fs::read_dir(root)? {
        let dir = entry?.path();
        if dir.join("Cargo.toml").is_file() {
            let name = dir.file_name().unwrap().to_str().unwrap();
            assert!(expected.remove(name), "unregistered effect crate {name}");
        }
    }
    assert!(expected.is_empty(), "missing effect crates: {expected:?}");
    Ok(())
}

#[test]
fn catalog_is_complete() {
    let mut ids = HashSet::new();
    let mut names = HashSet::new();
    let upstream: HashSet<_> = CATALOG
        .iter()
        .filter(|d| d.parent.is_none())
        .map(|d| d.name)
        .collect();
    assert_eq!(upstream.len(), 567);
    let variants: HashSet<_> = CATALOG
        .iter()
        .filter_map(|d| {
            let parent = d.parent?;
            assert!(upstream.contains(parent), "missing parent of {}", d.name);
            Some((d.name, d.id, parent))
        })
        .collect();
    assert_eq!(
        variants,
        HashSet::from([
            ("ClipOnly3Mod", "rsC3md", "ClipOnly3"),
            ("Madoggy", "rsMdog", "Mackity"),
            ("Slew4Mod", "rsS4md", "Slew4"),
        ])
    );
    assert_eq!(CATALOG.iter().filter(|d| d.mono).count(), 24);
    for d in CATALOG {
        assert!(
            d.id.starts_with("rs") && d.id.len() == 6 && d.id.is_ascii(),
            "{}",
            d.name
        );
        assert!(ids.insert(d.id) && names.insert(d.name), "{}", d.name);
        for p in d.params {
            assert!(
                !p.name.is_empty() && (0.0..=1.0).contains(&p.default),
                "{} {:?}",
                d.name,
                p.name
            );
        }
    }
}

#[test]
fn configured_latency_stays_within_the_reserved_history() {
    for d in CATALOG {
        for rate in [44_100.0, 48_000.0, 96_000.0, 192_000.0] {
            let default = d.latency_at(rate);
            let capacity = d.max_latency_at(rate);
            assert!(default <= capacity);
            if let Some(index) = d.setup_parameter() {
                assert_eq!(d.configured_latency(rate, |_| f32::NAN), default);
                let steps = d.menu_steps(index);
                assert!(steps > 0);
                let choices = (0..=steps).map(|choice| {
                    d.menu_value(index, choice).expect("reachable setup choice") as f32
                });
                let normalized = (-1..=steps as i32 + 1).map(|i| i as f32 / steps as f32);
                let delays = choices
                    .chain(normalized)
                    .map(|x| d.configured_latency(rate, |_| x));
                assert_eq!(delays.max(), Some(capacity));
            } else {
                assert_eq!(default, d.configured_latency(rate, |_| unreachable!()));
            }
        }
    }
}

fn exercise(d: &Descriptor, rate: f64, blocks: usize, single: bool) {
    let mut effect = (d.create)();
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
        v.parse()
            .expect("STRESS_BLOCKS must be a nonnegative integer")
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
        let mut effect = (d.create)();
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

fn find(name: &str) -> &'static Descriptor {
    CATALOG
        .iter()
        .find(|d| d.name == name)
        .unwrap_or_else(|| panic!("missing test effect {name}"))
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
        let mut fx = (d.create)();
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
        let mut fx = (d.create)();
        let mut left = [0.25; 256];
        let mut right = [-0.25; 256];
        fx.process(44100., &[1., 1., amount], &mut left, &mut right);
        assert!((left[255] - expected).abs() < 1e-12);
        assert!((right[255] + expected).abs() < 1e-12);
    }
}

#[test]
fn malformed_blocks_do_not_modify_audio_or_advance_state() {
    let d = find("PurestGain");
    let mut fx = (d.create)();
    let mut left = [0.5; 2];
    let mut right = [-0.5; 2];
    fx.process(44100., &[f32::NAN, 1.0], &mut left, &mut right);
    fx.process(44100., &[], &mut left, &mut right);
    fx.process(44100., &[0., 0.], &mut left, &mut right[0..1]);
    fx.process(0., &[0., 0.], &mut left, &mut right);
    fx.process(44100., &[0.5, 1.], &mut left, &mut right);
    assert_eq!((left, right), ([0.5; 2], [-0.5; 2]));
}

#[test]
fn console_x3_waits_for_a_valid_compressor_threshold() {
    for name in ["ConsoleX3", "ConsoleX3Mono"] {
        let d = find(name);
        let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
        for wet in [0.0, 1.0] {
            params[8] = 0.5;
            params[11] = wet;
            let mut fx = (d.create)();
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
    for rate in [176400., 192000.] {
        for (name, fine) in [("SampleDelay", 10), ("SampleUndelay", 100)] {
            let d = find(name);
            let mut fx = (d.create)();
            let index = rate as usize / 10 + fine;
            let mut left = vec![0.0; index + 2];
            let mut right = left.clone();
            left[0] = 1.0;
            right[0] = -1.0;
            fx.process_f32(rate, &[1.0, 1.0, 0.25, 1.0], &mut left, &mut right);
            for (i, (l, r)) in left.iter().zip(&right).enumerate() {
                let expected = if i == index {
                    0.75
                } else if i == index + 1 {
                    0.25
                } else {
                    0.0
                };
                assert!(
                    (l - expected).abs() < 1e-6 && (r + expected).abs() < 1e-6,
                    "{name} {rate} sample {i}"
                );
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
        (find("BitShiftPan").create)().process(44100.0, &[0.0, pan], &mut left, &mut right);
        assert_eq!([left[0], right[0]], [0.0, 0.0], "pan {pan}");
    }
}

#[test]
fn subnormal_inputs_match_silence_before_quantization() {
    for name in ["DeRez", "DeRez2", "DitherMeDiskers"] {
        let desc = find(name);
        let params = vec![0.5; desc.params.len()];
        for single in [false, true] {
            let render = |input: f64| {
                let mut effect = (desc.create)();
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
