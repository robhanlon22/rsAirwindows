//! Host-visible control behavior, including the original quantization boundaries.
#![forbid(unsafe_code)]

use airwindows_catalog::CATALOG;
use airwindows_dsp::Descriptor;

fn lookup(name: &str) -> &'static Descriptor {
    CATALOG
        .iter()
        .find(|d| d.name == name)
        .expect("effect is in the catalog")
}

#[test]
fn mastering_dither_quantizes_both_channels_except_in_bypass() {
    for name in ["Mastering", "Mastering2", "MasteringMono"] {
        let d = lookup(name);
        let mut params: Vec<_> = d.params.iter().map(|p| p.default).collect();
        let dither = d
            .params
            .iter()
            .position(|p| p.name == "Dither")
            .expect("Dither control");
        assert_eq!(d.display(dither, f64::from(params[dither])), "Bypass");
        for mode in 0..=5 {
            let value = f64::from(mode) / 5.0;
            let label = d.display(dither, value);
            params[dither] = value as f32;
            for single in [false, true] {
                let mut left = [0.123456; 32];
                let mut right = [-0.04321; 32];
                let mut processor = (d.create)();
                if single {
                    processor.process_f32(48000.0, &params, &mut left, &mut right);
                } else {
                    processor.process(48000.0, &params, &mut left, &mut right);
                }
                for samples in [left, right] {
                    let quantized = samples.iter().all(|x| (x * 8388608.0).fract() == 0.0);
                    assert_eq!(
                        quantized,
                        label != "Bypass",
                        "{name} {label} single={single}"
                    );
                }
            }
        }
    }
}

#[test]
fn units_curves_and_menus() {
    let gain = lookup("PurestGain");
    assert_eq!(gain.display(0, 0.5), "0");
    assert_eq!(gain.unit(0), "dB");
    assert_eq!(gain.parse_display(0, "20 dB"), Some(0.75));
    assert_eq!(gain.parse_display(0, "45 dB"), None);
    assert_eq!(lookup("ToTape7").display(7, 0.5), "68.75");
    assert_eq!(lookup("ToTape7Mono").display(7, 0.5), "112.5");
    assert_eq!(lookup("DeBess").display(4, 1.0), "Ess");
    assert_eq!(lookup("DeBess").display(4, 0.0), "Vox");
    assert_eq!(lookup("SampleUndelay").display(0, 0.0), "-50");
    assert_eq!(lookup("SampleUndelay").display(0, 1.0), "50");
    assert_eq!(lookup("DeBess").display(4, 0.49999), "Vox");
    assert_eq!(lookup("DeBess").display(4, 0.499991), "Ess");
    assert_eq!(lookup("SoftClock3").display(1, 0.9698), "31 (23)");
    assert_eq!(lookup("Fracture").display(2, 0.0), "-inf");
    assert_eq!(lookup("Fracture").parse_display(2, "-INF dB"), Some(0.0));
    assert_eq!(lookup("SampleUndelay").latency_at(96000.0), 4800);
    let dither = lookup("Ditherbox");
    assert_eq!(dither.menu_steps(0), 24);
    assert_eq!(dither.display(0, 0.0), "Trunc 16");
    assert_eq!(dither.display(0, 11.0 / 24.0), "Trunc 24");
}

#[test]
fn delay_edits_preserve_zero_and_fractional_offsets() {
    let delay = lookup("SampleDelay");
    assert_eq!(delay.parse_display(0, "0 ms"), Some(0.0));
    assert_eq!(delay.parse_display(1, "0 samples"), Some(0.0));
    assert_eq!(delay.parse_display(0, "12.5 ms"), Some(0.125));
    assert_eq!(delay.display(1, 0.125), "1.25");
    let undelay = lookup("SampleUndelay");
    assert_eq!(undelay.display(0, f64::from(0.005_f32)), "-49");
    assert_eq!(undelay.display(1, f64::from(0.005_f32)), "1");
    let node = lookup("NodeDither");
    assert_eq!(node.display(0, f64::from(node.params[0].default)), "4");
}

#[test]
fn menu_indices_match_single_precision_processing() {
    let mode = lookup("BiquadStereo");
    let edge = f64::from(0.5_f32.next_down());
    assert_eq!(mode.menu_index(0, edge), Some(2));
    assert_eq!(mode.display(0, edge), "Bandpass");
    assert_eq!(mode.menu_index(1, edge), None);
    assert_eq!(mode.menu_index(usize::MAX, edge), None);
    assert_eq!(mode.menu_index(0, f64::NAN), None);
}

#[test]
fn triplet_text_edits_match_the_clock_that_actually_plays() {
    let clock = lookup("SoftClock3");
    let render = |triplet| {
        let mut left = vec![0.0; 8192];
        let mut right = vec![0.0; left.len()];
        (clock.create)().process(
            44100.0,
            &[1.0, 0.2, 1.0, triplet, 0.0],
            &mut left,
            &mut right,
        );
        left
    };
    let straight = render(0.0);
    let swung = render(1.0);
    assert!(straight != swung, "fixture must reach a swung beat");
    let edge = (0.5 / 1.99) as f32;
    for x in [0.0, edge.next_down(), edge, edge.next_up(), 0.4, 1.0] {
        let audio = render(x);
        let label = clock.display(3, f64::from(x));
        assert_eq!(label, if audio == swung { "1" } else { "0" });
        let restored = clock.parse_display(3, &label).unwrap() as f32;
        assert!(
            audio == render(restored),
            "Triplet {x} changed after editing {label}"
        );
    }
}

#[test]
fn unknown_controls_have_no_metadata_or_text_edits() {
    for effect in CATALOG {
        for i in [effect.params.len(), usize::MAX] {
            assert_eq!(effect.unit(i), "");
            assert_eq!(effect.menu_steps(i), 0);
            assert_eq!(effect.menu_index(i, 0.0), None);
            assert_eq!(effect.display(i, 0.0), "");
            assert_eq!(effect.parse_display(i, "0"), None);
        }
    }
}

#[test]
fn sample_undelay_edits_survive_host_precision() {
    let delay = lookup("SampleUndelay");
    for i in 0..=100 {
        for (param, value) in [(0, i - 50), (1, i)] {
            let text = format!("{value} {}", delay.unit(param));
            let edited = delay.parse_display(param, &text).unwrap() as f32;
            assert_eq!(delay.display(param, f64::from(edited)), value.to_string());
        }
    }
}

#[test]
fn readouts_round_trip() {
    for effect in CATALOG {
        for (i, param) in effect.params.iter().enumerate() {
            for x in [0.0, 0.19, 0.5, 0.937, 1.0, f64::from(param.default)] {
                let label = effect.display(i, x);
                let restored = effect
                    .parse_display(i, &label)
                    .unwrap_or_else(|| panic!("{} {}: {label}", effect.name, param.name));
                assert_eq!(
                    effect.display(i, restored),
                    label,
                    "{} {}",
                    effect.name,
                    param.name
                );
            }
            let steps = effect.menu_steps(i);
            assert_eq!(effect.menu_value(i, steps + 1), None);
            for j in 0..=steps {
                if steps == 0 {
                    break;
                }
                let x = effect.menu_value(i, j).expect("reachable menu choice");
                assert_eq!(effect.menu_index(i, x), Some(j));
                let standard = j as f64 / steps as f64;
                if effect.menu_index(i, standard) == Some(j) {
                    assert_eq!(x, standard);
                }
                let label = effect.display(i, x);
                assert_eq!(
                    effect.parse_display(i, &label),
                    Some(x),
                    "{} {}",
                    effect.name,
                    param.name
                );
            }
            for invalid in ["nan", "inf", ""] {
                assert_eq!(effect.parse_display(i, invalid), None);
            }
        }
    }
}
