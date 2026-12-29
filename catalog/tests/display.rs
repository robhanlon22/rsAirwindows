//! Host-visible control behavior, including the original quantization boundaries.
#![forbid(unsafe_code)]

use airwindows_catalog::CATALOG;
use airwindows_dsp::Metadata;

fn lookup(name: &str) -> &'static Metadata {
    CATALOG
        .iter()
        .find(|d| d.name == name)
        .expect("effect is in the catalog")
}

#[test]
fn biquad_frequencies_follow_nyquist_including_the_alternate_bank() {
    for name in [
        "Biquad",
        "BiquadDouble",
        "BiquadTriple",
        "BiquadOneHalf",
        "BiquadStereo",
        "BiquadNonLin",
    ] {
        let d = lookup(name);
        let scale = if name == "BiquadOneHalf" { 100. } else { 200. };
        assert_eq!(d.unit(1), "% Nyquist");
        for x in [0., 0.5, 1.] {
            let cubic = if name == "BiquadStereo" { x } else { x * x * x };
            let expected = ((cubic * 0.9999 + 0.0001_f64) * 0.499).max(0.0001) * scale;
            let percent = d.display(1, x).parse::<f64>().unwrap();
            assert!((percent - expected).abs() < 1e-6, "{name} {x} {percent}");
        }
        let x = d.parse_display(1, "25 % Nyquist").unwrap();
        assert_eq!(d.display(1, x), "25");
        let limit = if name == "BiquadOneHalf" { "50" } else { "100" };
        assert_eq!(d.parse_display(1, limit), None);
        assert_eq!(d.parse_display(1, "3750 Hz"), None);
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
    assert_eq!(lookup("DeBess").display(4, 1.0), "Removed Signal");
    assert_eq!(lookup("DeBess").display(4, 0.0), "Processed");
    assert_eq!(lookup("SampleUndelay").display(0, 0.0), "-50");
    assert_eq!(lookup("SampleUndelay").display(0, 1.0), "50");
    assert_eq!(lookup("DeBess").display(4, 0.49999), "Processed");
    assert_eq!(lookup("DeBess").display(4, 0.499991), "Removed Signal");
    assert_eq!(lookup("SoftClock3").display(1, 0.9698), "31 (23 pulses)");
    assert_eq!(lookup("Fracture").display(2, 0.0), "-inf");
    assert_eq!(lookup("Fracture").parse_display(2, "-INF dB"), Some(0.0));
    assert_eq!(lookup("SampleUndelay").latency_at(96000.0), 4800);
    let dither = lookup("Ditherbox");
    assert_eq!(dither.menu_steps(0), 24);
    assert_eq!(dither.display(0, 0.0), "Truncate 16-bit");
    assert_eq!(dither.display(0, 11.0 / 24.0), "Truncate 24-bit");
}

#[test]
fn delay_edits_preserve_zero_and_fractional_offsets() {
    let delay = lookup("SampleDelay");
    assert_eq!(delay.parse_display(0, "0 ms"), Some(0.0));
    assert_eq!(delay.parse_display(1, "0 samples"), Some(0.0));
    assert_eq!(delay.parse_display(0, "12.5 ms"), Some(0.125));
    let text = delay.display(1, 0.125);
    assert_eq!(text, "1.25");
    assert_eq!(delay.unit(2), "samples");
    assert_eq!(delay.display(2, 1.), "1");
    for (i, span) in [(1, 10.), (2, 1.)] {
        let p = &delay.params[i];
        assert_eq!(p.host_value(1.), span / 44.1);
        assert_eq!(p.normalize_host_value(0.5 * span / 44.1), Some(0.5));
        assert_eq!(p.plain(0.5), span * 0.5);
    }
    assert_eq!(delay.parse_display(1, &text).unwrap() as f32, 0.125);
    let undelay = lookup("SampleUndelay");
    assert_eq!(undelay.display(0, f64::from(0.005_f32)), "-49");
    assert_eq!(undelay.display(1, f64::from(0.005_f32)), "0.0227");
    let node = lookup("NodeDither");
    assert_eq!(node.display(0, f64::from(node.params[0].default)), "0.0907");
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
            let physical = if param == 0 {
                f64::from(value)
            } else {
                f64::from(value) / 44.1
            };
            let text = format!("{physical:.4} ms");
            let edited = delay.parse_display(param, &text).unwrap() as f32;
            let actual: f64 = delay.display(param, f64::from(edited)).parse().unwrap();
            assert!(
                (actual - physical).abs() < 0.000051,
                "{param} {value} {text} became {actual}"
            );
        }
    }
}

#[test]
fn readouts_round_trip() {
    for effect in CATALOG {
        for (i, param) in effect.params.iter().enumerate() {
            let positions = (0..=16).map(|step| f64::from(step) / 16.0);
            for x in positions.chain([0.19, 0.937, f64::from(param.default)]) {
                let label = effect.display(i, x);
                let restored = effect
                    .parse_display(i, &label)
                    .unwrap_or_else(|| panic!("{} {}: {label}", effect.name, param.name));
                // VST3 separates the unit. CLAP and AU include it in the edit.
                let full = format!("{label}{}{}", effect.unit_separator(i), effect.unit(i));
                assert_eq!(
                    effect.parse_display(i, &full),
                    Some(restored),
                    "{} {}: {full}",
                    effect.name,
                    param.name
                );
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

#[test]
fn control_labels_fit_host_fields_and_identify_one_value() {
    use std::collections::HashSet;

    for effect in CATALOG {
        let mut names = HashSet::from([String::from("bypass")]);
        let mut compact = names.clone();
        for (i, p) in effect.params.iter().enumerate() {
            for (label, max, seen) in [(p.name, 51, &mut names), (p.short_name, 16, &mut compact)] {
                assert!(
                    label.is_ascii() && label.trim() == label && (1..=max).contains(&label.len()),
                    "{} {label:?}",
                    effect.name
                );
                assert!(
                    seen.insert(label.to_ascii_lowercase()),
                    "duplicate {} {label:?}",
                    effect.name
                );
            }
            let Some(menu) = effect.menu(i) else { continue };
            assert_eq!(effect.unit(i), "");
            let mut labels = HashSet::new();
            for (choice, &label) in menu.labels.iter().enumerate() {
                assert_eq!(label, label.trim());
                assert!(
                    !label.is_empty()
                        && !label.chars().any(char::is_control)
                        && label.encode_utf16().count() < 128
                        && labels.insert(label.to_lowercase()),
                    "{} {} {label:?}",
                    effect.name,
                    p.name
                );
                // VST3 hosts can send any of the evenly spaced step positions.
                let x = choice as f64 / effect.menu_steps(i) as f64;
                assert_eq!(effect.display(i, x), label, "{} {}", effect.name, p.name);
            }
        }
    }
}

#[test]
fn continuous_automation_preserves_the_processors_float32_values() {
    for d in CATALOG {
        for (i, p) in d.params.iter().enumerate() {
            if d.menu(i).is_some() {
                continue;
            }
            for x in [0.0, 0.001, 0.19, 0.5, 0.937, 1.0, p.default] {
                let plain = p.host_value(f64::from(x));
                assert!(plain.is_finite());
                let restored = p.normalize_host_value(plain).unwrap();
                assert_eq!(restored as f32, x, "{} {}", d.name, p.name);
            }
            for bad in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
                assert_eq!(p.normalize_host_value(bad), None);
            }
        }
    }
}

#[test]
fn readouts_match_the_signal_path() {
    for (name, i, x, value, unit) in [
        ("ADT", 1, 0.5, "6.7885", "ms"),
        ("ADT", 3, 1.0, "108.6168", "ms"),
        ("CStrip", 10, 1.0, "15.873", "ms"),
        ("PurestEcho", 0, 1.0, "740.7778", "ms"),
        ("ADT", 5, 1.0, "100", "%"),
        ("BitGlitter", 0, 1.0, "25.7143", "dB"),
        // The subtraction still rounds to -16 in processor precision.
        ("BitShiftGain", 0, f64::from(1.0e-9_f32), "-16", "bits"),
        ("Biquad2", 1, 0.5, "4299.75", "Hz"),
        ("Biquad2", 2, 0.0, "1", ""),
        ("Channel4", 1, 0.125, "12.5", "%"),
        ("ChannelX", 1, 0.12625, "25.25", "%"),
        // Half of the 44,000-step design recording, at 44.1 kHz.
        ("TapeDelay", 2, 0.5, "498.8662", "ms"),
        ("RingModulator", 0, 0.5, "219.335", "Hz"),
        ("SoftClock3", 2, 0.0, "0.125", "pulses/beat"),
        ("Mackity", 0, 0.1, "0", "dB"),
        ("Madoggy", 0, 0.0, "-inf", "dB"),
        ("Madoggy", 2, 2.0 / 3.0, "4×", ""),
        ("Madoggy", 3, 1.0, "1202", ""),
        // Both products round up to the integer in f32, but not in f64.
        (
            "PitchNasty",
            0,
            f64::from(5.0_f32 / 24.0),
            "-7",
            "semitones",
        ),
        (
            "PitchNasty",
            2,
            f64::from(11.0_f32 / 72.0),
            "-25",
            "semitones",
        ),
    ] {
        let d = lookup(name);
        assert_eq!(d.display(i, x), value, "{name}");
        assert_eq!(d.unit(i), unit, "{name}");
        let label = format!("{value}{}{unit}", d.unit_separator(i));
        let parsed = d.parse_display(i, &label).expect("value with unit");
        assert_eq!(d.display(i, parsed), value, "{name}");
    }
}

#[test]
fn edits_round_trip_at_adjacent_processor_positions_and_keep_stored_clap_ranges() {
    let prime = lookup("PrimeFIR");
    for x in [0.5_f32.next_down(), 0.5, 0.5_f32.next_up()] {
        let text = prime.display(2, f64::from(x));
        assert_eq!(prime.parse_display(2, &text).unwrap() as f32, x);
    }
    let fracture = lookup("Fracture");
    assert_eq!(fracture.display(1, 0.), "1");
    assert_eq!(fracture.unit(1), "π");
    assert_eq!(fracture.parse_display(1, "1 π"), Some(0.));
    assert_eq!(fracture.display(1, 1.), "3.999");
    let colors = lookup("BussColors4");
    for index in [1, 2] {
        let p = &colors.params[index];
        assert_eq!(p.host_value(0.), -18.);
        assert_eq!(p.host_value(1.), 18.);
        assert_eq!(colors.display(index, 1.), "25.7143");
        assert_eq!(p.normalize_host_value(9.), Some(0.75));
        assert!((p.plain(0.75) - 90. / 7.).abs() < 1e-12);
    }
}

#[test]
fn routing_and_delay_tail_bounds_follow_the_rate() {
    for rate in [
        44100_f64, 44101., 48000., 69999., 70000., 70001., 88200., 96000., 176400., 191999.,
        192000.,
    ] {
        for name in [
            "BitDualPan",
            "BitShiftPan",
            "BitShiftGain",
            "Flipity",
            "LeftoMono",
            "RightoMono",
        ] {
            assert_eq!(lookup(name).tail_at(rate), Some(0), "{name}");
        }
        // Integer multiples use exact taps. For fractional positions
        // include the far side of each centered interpolation kernel.
        let support = if rate % 44100. == 0. {
            0
        } else if rate < 70000. {
            12
        } else {
            3
        };
        let delay = (rate / 10.) as u32 + 11;
        assert_eq!(lookup("SampleDelay").tail_at(rate), Some(delay), "{rate}");
        // The positive end of SampleUndelay is +50 ms + 101 design
        // samples after the reported dry frame. For a fractional 50 ms
        // the maximum advance also needs the near side of the filter.
        let undelay = lookup("SampleUndelay");
        let latency = (rate / 20.).ceil() as u32 + if rate % 20. == 0. { 0 } else { support };
        let last = latency + (2306. * rate / 44100.) as u32 + support;
        assert_eq!(undelay.latency_at(rate), latency, "{rate}");
        assert_eq!(undelay.tail_at(rate), Some(last), "{rate}");
        assert_eq!(lookup("Meltdown").latency_at(rate), 0);
        assert_eq!(lookup("Meltdown").tail_at(rate), Some(0));
        assert_eq!(lookup("SoftClock3").tail_at(rate), None);
    }
}

#[test]
fn calibrated_controls_report_physical_units_and_actual_lower_limits() {
    let room = lookup("Ultralight");
    assert_eq!(room.unit(4), "ms");
    for (position, text) in [(0., "0"), (0.5, "21.3333"), (1., "85.3333")] {
        assert_eq!(room.display(4, position), text);
        let parsed = room.parse_display(4, text).unwrap();
        assert_eq!(room.display(4, f64::from(parsed as f32)), text);
    }
    for (name, basis) in [("Energy", ""), ("Energy2", " at 44.1 kHz")] {
        for (i, band) in lookup(name).params[..8].iter().enumerate() {
            assert!(band.name.contains(&format!("{} samples{basis})", i + 2)));
        }
    }
    for (name, floor) in [
        ("XHighpass", "44.1"),
        ("XLowpass", "44.1"),
        ("XBandpass", "2.205"),
        ("XNotch", "13.23"),
        ("BiquadPlus", "4.41"),
        ("XRegion", "3.969"),
        ("ZRegion", "3.969"),
        ("ZRegion2", "3.969"),
    ] {
        let d = lookup(name);
        for slot in 1..=if name.contains("Region") { 2 } else { 1 } {
            assert_eq!(d.unit(slot), "Hz");
            assert_eq!(d.display(slot, 0.), floor, "{name}");
            assert_eq!(d.display(slot, 1.), "20000");
        }
    }
    assert_eq!(lookup("XHighpass").display(1, 0.25), "44.1");
}
