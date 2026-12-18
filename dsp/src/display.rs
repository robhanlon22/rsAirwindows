//! Formatting and text edits for normalized plug-in controls.
//! Each parameter declares its own unit, scale and menu at the effect site.

use crate::descriptor::{Menu, Metadata, Scale};

impl Metadata {
    /// Unit shown next to the value, or an empty string for a unitless or unknown control.
    pub fn unit(&self, index: usize) -> &'static str {
        self.params.get(index).map_or("", |param| param.unit)
    }

    /// Separator between a readout and its unit in a single text field.
    pub fn unit_separator(&self, index: usize) -> &'static str {
        match self.unit(index) {
            "" | "°" | "%" | "% of Nyquist" | ":1" | "×" => "",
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
            "°" | "%" | "% of Nyquist" | "dB" | "kHz" | "ips" | "ms" | "min" | "samples"
            | "semitones" | ":1" => 4,
            _ => 6,
        };
        let mut text = format!("{value:.precision$}");
        text.truncate(text.trim_end_matches('0').trim_end_matches('.').len());
        if text == "-0" {
            return "0".into();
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
                    return self.rounded_endpoint(index, value, 1.0);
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
                    return self.rounded_endpoint(index, value, end);
                }
                if let Scale::Linear { min, span } = param.scale {
                    return Some((value - min) / span);
                }
                inverse(|x| param.plain(x), value)
            }
        }
    }

    // A rounded endpoint can lie just outside the exact range. Accept
    // that readout without silently clamping other out-of-range edits.
    fn rounded_endpoint(&self, index: usize, value: f64, end: f64) -> Option<f64> {
        (self.display(index, end).parse::<f64>().ok()? == value).then_some(end)
    }
}

// All numeric curves increase monotonically. Invert the same function used
// for display rather than maintain duplicate formulas. For quantized values
// choose the center of the matching interval to survive conversion to f32.
fn inverse(curve: impl Fn(f64) -> f64, value: f64) -> Option<f64> {
    let bound = |upper: bool| {
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..52 {
            let mid = (lo + hi) * 0.5;
            let at = curve(mid);
            if at < value || (upper && at == value) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo + hi) * 0.5
    };
    let x = (bound(false) + bound(true)) * 0.5;
    let x = if x < 1.0e-14 {
        0.0
    } else if x > 1.0 - 1.0e-14 {
        1.0
    } else {
        x
    };
    ((curve(x) - value).abs() < 1.0e-7).then_some(x)
}
