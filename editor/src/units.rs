//! Desk readouts and numeric entry share a single curve. The host continues
//! to see the original descriptor, normalized values and automation lanes.
use crate::layout::DISPLAY;
use airwindows_dsp::{
    Metadata, Parameter,
    console::{meter, strip, x3},
    linked::pop,
};

#[derive(Clone, Copy)]
struct Scale {
    unit: &'static str,
    curve: fn(f64) -> f64,
    reversed: bool,
}

impl Scale {
    fn at(self, x: f64) -> f64 {
        (self.curve)(if self.reversed { 1. - x } else { x })
    }

    fn parse(self, text: &str) -> Option<f64> {
        if self.unit == "dB" && text == "-inf" && self.at(0.) == f64::NEG_INFINITY {
            return Some(0.);
        }
        let value = text.parse::<f64>().ok()?;
        if !value.is_finite() {
            return None;
        }
        // Accept a rounded endpoint as shown, never clamp an unrelated edit.
        let param = Parameter::new("Readout", 0.).curve(self.curve);
        let endpoint = value.clamp(param.numeric(0.), param.numeric(1.));
        if (value - endpoint).abs() > 0.05 {
            return None;
        }
        let x = param.normalize_numeric(endpoint);
        Some(if self.reversed { 1. - x } else { x })
    }
}

fn db(gain: f64) -> f64 {
    20. * gain.log10()
}

fn scale(desc: &Metadata, id: usize) -> Option<Scale> {
    let name = desc.params.get(id)?.name;
    let unit = |unit, curve: fn(f64) -> f64| Scale {
        unit,
        curve,
        reversed: false,
    };
    let time = |curve| unit("ms", curve);
    let gain = |curve| unit("dB", curve);
    let hz = |curve| unit("Hz", curve);
    let falling = |curve| Scale {
        reversed: true,
        ..hz(curve)
    };
    let desk = desc.name;
    // dB on the fader is relative to its unity position, before panning
    // and any fixed channel/buss compensation.
    Some(match (desk, name) {
        ("ConsoleR" | "ConsoleRMono" | "ConsoleX3" | "ConsoleX3Mono", "Fader") => {
            gain(|x| db(x * x))
        }
        (_, "Fader" | "Air" | "Fire" | "Stone") => gain(|x| db(strip::fader_gain(x * 2.))),
        // Nominal isolated band gain over all passes. Crush, resonance
        // and parallel EQ returns are intensities, not calibrated gains.
        ("ConsoleX3", "High" | "High Mid" | "Low Mid" | "Bass") => {
            gain(|x| 3. * db(x3::band_gain(x, false)))
        }
        ("ConsoleX3Mono", "High" | "High Mid" | "Low Mid" | "Bass") => {
            gain(|x| 3. * db(x3::band_gain(x, true) / x3::band_gain(0.5, true)))
        }
        (
            "ConsoleX2Channel" | "ConsoleX2Pre" | "ConsoleX2Buss",
            "High" | "High Mid" | "Low Mid" | "Bass",
        ) => gain(|x| 4. * db(strip::tone_gain(x))),
        ("ConsoleHChannel" | "ConsoleHPre" | "ConsoleHBuss", "High" | "Mid" | "Low") => {
            gain(|x| 2. * db(strip::tone_gain(x)))
        }
        ("ConsoleR" | "ConsoleRMono", "Drive") => gain(|x| db(x * 10.)),
        ("ConsoleR" | "ConsoleRMono", "Attack") => time(|x| meter::bezier_ms::<true>(x, 0., 0.)[0]),
        ("ConsoleR" | "ConsoleRMono", "Release") => {
            time(|x| meter::bezier_ms::<true>(0., x, 0.)[1])
        }
        ("ConsoleR" | "ConsoleRMono", "Smooth") => time(|x| meter::bezier_ms::<true>(0., 0., x)[2]),
        ("ConsoleX3" | "ConsoleX3Mono", "Input") => gain(|x| db(x * 2.)),
        ("ConsoleX3" | "ConsoleX3Mono", "Tape Drive") => gain(|x| db(x * 3. + 1.)),
        ("ConsoleX3" | "ConsoleX3Mono", "Attack") => {
            time(|x| meter::bezier_ms::<false>(x, 0., 0.)[0])
        }
        ("ConsoleX3" | "ConsoleX3Mono", "Release") => {
            time(|x| meter::bezier_ms::<false>(0., x, 0.)[1])
        }
        ("ConsoleX3" | "ConsoleX3Mono", "Smooth") => {
            time(|x| meter::bezier_ms::<false>(0., 0., x)[2])
        }
        ("ConsoleX3" | "ConsoleX3Mono", "Lowpass Depth" | "Highpass Depth") => {
            unit("poles", |x| (x * 3.).powi(3) + 1.)
        }
        ("ConsoleXChannel" | "ConsoleXPre", "Highpass") => hz(|x| x * 330. + 20.),
        ("ConsoleXChannel" | "ConsoleXPre", "Lowpass") => falling(|x| x * x * 17000. + 3000.),
        ("ConsoleXBuss", "Lowpass") => falling(|x| x.powi(3) * 24000. + 10.),
        ("ConsoleXBuss", "Highpass") | ("ConsoleHBuss", "Highpass" | "Lowpass") => {
            hz(|x| x.powi(3) * 24000. + 10.)
        }
        (
            _,
            "Gate"
            | "Fire Gate Threshold"
            | "Stone Gate Threshold"
            | "Fire Compressor Threshold"
            | "Stone Compressor Threshold",
        ) => gain(|x| db(x.powi(4))),
        (_, "Fire Compressor Attack" | "Stone Compressor Attack") => {
            time(|x| pop::Settings::console_periods_ms(x, 0., 0.)[0])
        }
        (_, "Fire Compressor Release" | "Stone Compressor Release") => {
            time(|x| pop::Settings::console_periods_ms(0., x, 0.)[1])
        }
        (_, "Fire Gate Release" | "Stone Gate Release") => {
            time(|x| pop::Settings::console_periods_ms(0., 0., x)[2])
        }
        (_, "Attack") => time(|x| meter::dynamics_ms(x, 0.)[0]),
        (_, "Release") => time(|x| meter::dynamics_ms(0., x)[1]),
        _ => return None,
    })
}

pub(crate) fn entry_unit(desc: &Metadata, id: usize) -> &'static str {
    scale(desc, id).map_or_else(|| desc.unit(id), |s| s.unit)
}

// Do not consume a DAW's single-key shortcuts merely because a dial is
// focused. Accept letters only while completing a supported numeric entry.
pub(crate) fn accepts(desc: &Metadata, id: usize, prefix: &str, key: &str) -> bool {
    if key.is_empty() || prefix.ends_with(['%', 'k']) || prefix == "-inf" {
        return false;
    }
    if key
        .bytes()
        .all(|c| c.is_ascii_digit() || b".-+".contains(&c))
    {
        return true;
    }
    let text = format!("{prefix}{key}");
    if text.ends_with('%') || text.ends_with('k') {
        let numeric = &text[..text.len() - 1];
        return numeric.parse::<f64>().is_ok_and(f64::is_finite)
            && if text.ends_with('%') {
                desc.unit(id) == "%"
            } else {
                entry_unit(desc, id) == "Hz"
            };
    }
    "-inf".starts_with(&text) && parse(desc, id, "-inf").is_some()
}

pub(crate) fn parse(desc: &Metadata, id: usize, text: &str) -> Option<f64> {
    if desc.unit(id) == "%" && text.ends_with('%') {
        return desc.parse_display(id, text);
    }
    let hz;
    let text = if let Some(khz) = text.strip_suffix('k') {
        if entry_unit(desc, id) != "Hz" {
            return None;
        }
        hz = (khz.parse::<f64>().ok()? * 1000.).to_string();
        &hz
    } else {
        text
    };
    if let Some(scale) = scale(desc, id) {
        return scale.parse(text);
    }
    if desc.params.get(id)?.name == "Trim" {
        return desc.parse_display(id, &format!("{text}×"));
    }
    desc.parse_display(id, text)
}

fn decimal(v: f64) -> String {
    let s = format!("{v:.1}");
    let s = s.strip_suffix(".0").unwrap_or(&s);
    if s == "-0" { "0".into() } else { s.into() }
}

pub(crate) fn readout(desc: &Metadata, id: usize, value: f32) -> String {
    if id == DISPLAY {
        return match value {
            0. => "Peak".into(),
            0.5 => "Slew".into(),
            1. => "Zero".into(),
            x if x < 0.5 => format!("{:.0}% slew", 200. * x),
            x => format!("{:.0}% zero", 200. * x - 100.),
        };
    }
    let param = &desc.params[id];
    let x = f64::from(value);
    match param.name {
        "Expansion/Compression" => {
            return match value {
                0.5 => "Dry".into(),
                x if x < 0.5 => format!("Exp {}%", decimal(100. - f64::from(x) * 200.)),
                _ => format!("Comp {}%", decimal(x * 200. - 100.)),
            };
        }
        "Channel/Bus" => {
            return match value {
                0. => "Channel".into(),
                0.5 => "Pre".into(),
                1. => "Buss".into(),
                x if x < 0.5 => format!("{:.0}% Ch", 100. - 200. * x),
                x => format!("{:.0}% Bus", 200. * x - 100.),
            };
        }
        "Pan" => {
            return match value {
                0.5 => "C".into(),
                _ => format!(
                    "{} {}",
                    decimal((x - 0.5).abs() * 200.),
                    if value < 0.5 { "L" } else { "R" }
                ),
            };
        }
        "Highpass" | "Lowpass" if value == param.default => return "Off".into(),
        "Tape Drive" if value == 0. || (desc.name.starts_with("ConsoleX3") && x < 0.0001) => {
            return "Off".into();
        }
        "Threshold" if value == 1. || (desc.name.starts_with("ConsoleX3") && x > 0.9999) => {
            return "Off".into();
        }
        _ => {}
    }
    let (v, unit) =
        scale(desc, id).map_or_else(|| (param.plain(x), desc.unit(id)), |s| (s.at(x), s.unit));
    match unit {
        "Hz" if v >= 1000. => format!("{:.2} kHz", v / 1000.),
        "dB" if v == f64::NEG_INFINITY => "−∞ dB".into(),
        "poles" if v == 1. => "1 pole".into(),
        "Hz" | "ms" | "dB" | "poles" => format!("{} {unit}", decimal(v)),
        "%" => format!("{}%", decimal(v)),
        _ => desc.display(id, x),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::consoles;

    fn console(name: &str) -> &'static Metadata {
        consoles()
            .find(|d| d.name == name)
            .expect("supported console")
    }

    #[test]
    fn gain_entry_uses_the_real_fader_law_and_keeps_percent_as_an_alternative() {
        for desc in consoles() {
            let fader = desc.params.len() - 1;
            let unity = f64::from(desc.params[fader].default);
            assert_eq!(readout(desc, fader, 0.), "−∞ dB");
            assert_eq!(readout(desc, fader, unity as f32), "0 dB");
            assert_eq!(parse(desc, fader, "-inf"), Some(0.));
            assert_eq!(
                parse(desc, fader, "0").map(|v| v as f32),
                Some(unity as f32)
            );
            assert_eq!(parse(desc, fader, "100%"), Some(1.));
            assert_eq!(parse(desc, fader, "999"), None);
            let knob = parse(desc, fader, "-6").expect("6 dB cut");
            let multiplier = if unity == 1. {
                knob * knob
            } else {
                strip::fader_gain(2. * knob)
            };
            assert!(
                (multiplier - 10_f64.powf(-0.3)).abs() < 1e-12,
                "{}",
                desc.name
            );
        }
    }

    #[test]
    fn numeric_entry_follows_both_filter_directions_and_menu_multipliers() {
        let x = console("ConsoleXChannel");
        let buss = console("ConsoleXBuss");
        assert_eq!(readout(x, 0, 0.), "Off");
        assert_eq!(readout(x, 0, 0.5), "185 Hz");
        assert_eq!(readout(x, 1, 0.5), "7.25 kHz");
        assert_eq!(readout(buss, 1, 0.5), "3.01 kHz");
        assert_eq!(parse(x, 1, "7.25k").map(|v| v as f32), Some(0.5));
        assert_eq!(parse(x, 1, "7250").map(|v| v as f32), Some(0.5));
        assert_eq!(parse(x, 0, "-inf"), None);
        assert_eq!(parse(x, 0, "400"), None);
        let h = console("ConsoleHChannel");
        assert_eq!(parse(h, 6, "5k").map(|v| v as f32), Some(0.5));
        let trim = parse(h, 0, "2").expect("trim");
        assert_eq!(h.display(0, trim), "2×");
    }

    #[test]
    fn suffixes_do_not_capture_unrelated_shortcuts() {
        let x = console("ConsoleXChannel");
        for key in ["k", "i", "n", "f", "%"] {
            assert!(!accepts(x, 0, "", key));
            assert!(!accepts(x, 36, "", key));
        }
        assert!(accepts(x, 1, "7.25", "k"));
        assert!(!accepts(x, 36, "7.25", "k"));
        assert!(accepts(x, 36, "-i", "n"));
        assert!(!accepts(x, 1, "-", "i"));
        assert!(accepts(x, 36, "", "72%"));
        assert!(!accepts(x, 36, "72%", "1"));
        let x3 = console("ConsoleX3");
        for (text, shown) in [("-50", "Exp 50%"), ("0", "Dry"), ("100", "Comp 100%")] {
            let x = parse(x3, 11, text).expect("bipolar percentage");
            assert_eq!(readout(x3, 11, x as f32), shown);
        }
    }

    #[test]
    fn every_calibrated_control_round_trips_in_the_display_domain() {
        for desc in consoles() {
            for (id, param) in desc.params.iter().enumerate() {
                let Some(s) = scale(desc, id) else { continue };
                for i in 0..=100 {
                    let raw = f64::from(i) / 100.;
                    let physical = s.at(raw);
                    assert!(!physical.is_nan());
                    let edit = s.parse(&physical.to_string()).expect("editor unit");
                    let result = s.at(f64::from(edit as f32));
                    // Quantized detector windows can round-trip to an interior
                    // point. The displayed physical value must still agree.
                    assert!(
                        physical == result
                            || (physical - result).abs() < 1e-5 * physical.abs().max(1.),
                        "{} {} at {raw}: {physical} -> {edit} -> {result}",
                        desc.name,
                        param.name
                    );
                }
                assert_eq!(s.parse("NaN"), None);
                assert_eq!(s.parse("+inf"), None);
            }
        }
    }
}
