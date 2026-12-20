//! Formatting and text edits for normalized plug-in controls.
//! Each parameter declares its own unit, scale and menu at the effect site.

use crate::descriptor::{Menu, Metadata, Parameter, Scale};

impl Metadata {
    /// Unit shown next to the value, or an empty string for a unitless or unknown control.
    pub fn unit(&self, index: usize) -> &'static str {
        self.params.get(index).map_or("", |param| param.unit)
    }

    /// Separator between a readout and its unit in a single text field.
    pub fn unit_separator(&self, index: usize) -> &'static str {
        match self.unit(index) {
            "" | "°" | "%" | ":1" | "×" => "",
            _ => " ",
        }
    }

    /// The named choices of a discrete parameter, in host index order.
    pub fn menu(&self, index: usize) -> Option<Menu> {
        match self.params.get(index)?.scale {
            Scale::Menu(menu) if menu.labels.len() >= 2 => Some(menu),
            _ => None,
        }
    }

    /// Number of intervals in a named menu. Zero denotes a continuous control.
    pub fn menu_steps(&self, index: usize) -> usize {
        self.menu(index).map_or(0, |menu| menu.labels.len() - 1)
    }

    /// The selected menu entry, using the same control precision as the DSP.
    pub fn menu_index(&self, index: usize, normalized: f64) -> Option<usize> {
        let menu = self.menu(index)?;
        normalized
            .is_finite()
            .then(|| menu.index(normalized.clamp(0.0, 1.0) as f32))
    }

    /// Return a normalized value selecting `choice`, or `None` for an
    /// unknown control, non-menu parameter or unreachable choice.
    pub fn menu_value(&self, index: usize, choice: usize) -> Option<f64> {
        self.menu(index)?.normalized(choice)
    }

    /// Format a normalized value. Hosts should show the unit separately.
    pub fn display(&self, index: usize, normalized: f64) -> String {
        let Some(param) = self.params.get(index) else {
            return String::new();
        };
        if !normalized.is_finite() {
            return String::new();
        }
        let x = normalized.clamp(0.0, 1.0);
        if let Scale::Menu(menu) = param.scale {
            return menu
                .labels
                .get(menu.index(x as f32))
                .copied()
                .unwrap_or_default()
                .to_owned();
        }
        let value = param.plain(x);
        // Suppress Float32 roundoff such as 40.000001% at a 0.4 setting.
        let precision = match param.unit {
            "Hz" => 3,
            "°" | "%" | "dB" | "kHz" | "ips" | "ms" | "min" | "samples" | "semitones" | ":1" => 4,
            _ => 6,
        };
        // Keep short readouts whenever the edit still selects this f32.
        // A one-ulp rounding error can change a delay tap or an entire mode.
        // Work in processor precision for any extra digits, so reformatting
        // the parsed value also yields the same string.
        let mut text = decimal(value, precision);
        if matches!(
            param.scale,
            Scale::Normalized | Scale::Linear { .. } | Scale::Gain { .. }
        ) && value.is_finite()
        {
            let original = x as f32;
            let physical = param.plain(f64::from(original));
            for digits in precision..=12 {
                if digits != precision {
                    text = decimal(physical, digits);
                }
                if let Ok(y) = text.parse::<f64>()
                    && param.normalize_numeric(y) as f32 == original
                {
                    return text;
                }
            }
            return physical.to_string();
        }
        text
    }

    /// Parse a DAW text edit without accepting invalid or out-of-range state.
    pub fn parse_display(&self, index: usize, text: &str) -> Option<f64> {
        let param = self.params.get(index)?;
        let text = text.trim();
        let text = text.strip_suffix(param.unit).unwrap_or(text).trim_end();
        match param.scale {
            Scale::Menu(menu) => {
                let i = menu
                    .labels
                    .iter()
                    .position(|s| s.eq_ignore_ascii_case(text))?;
                menu.normalized(i)
            }
            Scale::Custom(_, parse) => parse(text).filter(|x| (0.0..=1.0).contains(x)),
            Scale::Normalized => {
                let value = text.parse::<f64>().ok()?;
                (0.0..=1.0).contains(&value).then_some(value)
            }
            Scale::Gain { maximum, exponent } => {
                if text.eq_ignore_ascii_case("-inf") {
                    return Some(0.0);
                }
                let value = text.parse::<f64>().ok()?;
                if !value.is_finite() {
                    return None;
                }
                if value > param.plain(1.0) {
                    return self.rounded_readout(index, value, 1.0);
                }
                let x = (10.0_f64.powf(value / 20.0) / maximum).powf(1.0 / exponent);
                (x > 0.0).then_some(x.min(1.0))
            }
            Scale::Linear { .. } | Scale::Curve(_) => {
                let value = text.parse::<f64>().ok()?;
                if !value.is_finite() {
                    return None;
                }
                if value < param.plain(0.0) || value > param.plain(1.0) {
                    let end = f64::from(value > param.plain(1.0));
                    return self.rounded_readout(index, value, end);
                }
                if let Scale::Linear { min, span } = param.scale {
                    return Some((value - min) / span);
                }
                let x = inverse_position(|x| param.plain(x), value);
                if (param.plain(x) - value).abs() < 1e-7 {
                    Some(x)
                } else {
                    // A discrete time bin can be an exact number of
                    // design frames but a repeating decimal in ms.
                    self.rounded_readout(index, value, x)
                }
            }
        }
    }

    // A rounded endpoint can lie just outside the exact range. Accept
    // that readout without silently clamping other out-of-range edits.
    fn rounded_readout(&self, index: usize, value: f64, end: f64) -> Option<f64> {
        (self.display(index, end).parse::<f64>().ok()? == value).then_some(end)
    }
}

fn decimal(value: f64, precision: usize) -> String {
    let mut text = format!("{value:.precision$}");
    text.truncate(text.trim_end_matches('0').trim_end_matches('.').len());
    if text == "-0" { "0".into() } else { text }
}

impl Parameter {
    /// Physical numeric value for hosts with separate normalized automation.
    /// Reserve a finite dB value below the smallest nonzero processor gain
    /// for digital silence. Text still uses `-inf`.
    pub fn numeric(&self, normalized: f64) -> f64 {
        let value = self.plain(normalized.clamp(0., 1.));
        if value == f64::NEG_INFINITY {
            match self.scale {
                Scale::Gain { .. } => self.plain(f64::from(f32::from_bits(1))).floor() - 1.,
                _ => -1000.,
            }
        } else {
            value
        }
    }

    /// Invert a numeric edit, selecting a stable point inside each plateau.
    /// The caller handles named menus according to the host's step rules.
    pub fn normalize_numeric(&self, value: f64) -> f64 {
        if !value.is_finite() || value <= self.numeric(0.) {
            return 0.;
        }
        if value >= self.numeric(1.) {
            return 1.;
        }
        match self.scale {
            Scale::Normalized => value,
            Scale::Linear { min, span } => (value - min) / span,
            Scale::Gain { maximum, exponent } => {
                (10.0_f64.powf(value / 20.0) / maximum).powf(1.0 / exponent)
            }
            Scale::Curve(_) | Scale::Custom(_, _) | Scale::Menu(_) => {
                inverse_position(|x| self.numeric(x), value)
            }
        }
    }
}

// All numeric curves increase monotonically. Invert the same function used
// for display rather than maintain duplicate formulas. For quantized values
// choose the center of the matching interval to survive conversion to f32.
fn inverse_position(curve: impl Fn(f64) -> f64, value: f64) -> f64 {
    let bound = |target: f64, upper: bool| {
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..52 {
            let mid = (lo + hi) * 0.5;
            let at = curve(mid);
            if at < target || (upper && at == target) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo, hi)
    };
    // A numeric edit can fall in a gap (for example 140.8 BPM on an
    // integer clock). Select the nearest reachable value before centering.
    let (lo, hi) = bound(value, false);
    let below = curve(lo);
    let above = curve(hi);
    let target = if above - below < 1e-7 {
        value
    } else if value - below < above - value {
        below
    } else {
        above
    };
    let x = (bound(target, false).1 + bound(target, true).0) * 0.5;
    if x < 1.0e-14 {
        0.0
    } else if x > 1.0 - 1.0e-14 {
        1.0
    } else {
        x
    }
}
