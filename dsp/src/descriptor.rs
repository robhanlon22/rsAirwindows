//! Static catalog metadata. The array length binds the processor's parameter
//! count to its controls so a host can never supply a stale declared count.
use crate::processor::{Dual, Effect, Kernel, make};

/// Vendor shown in plug-in browsers for both macOS formats.
pub const VENDOR: &str = "rsAirwindows";
const NAME_PREFIX: &str = "rs";

/// Stable plug-in identity, controls and processor constructor shared by both hosts.
#[derive(Debug)]
pub struct Descriptor {
    /// Canonical case-sensitive name for source lookups and stable bundle IDs.
    /// Use [Self::plugin_name] for display in the host.
    pub name: &'static str,
    /// Stable six-byte ID shared by both adapters, including the `rs` prefix.
    pub id: &'static str,
    /// Canonical name of the upstream parent for a fork-only variant.
    pub parent: Option<&'static str>,
    latency_source: Latency,
    /// Host controls in the order used by automation and saved sessions.
    pub params: &'static [Parameter],
    /// Whether the processor uses independent mono kernels for each channel.
    pub mono: bool,
    /// Delay in samples at 44.1 kHz with factory defaults.
    /// Use [`Self::configured_latency`] for the current session.
    pub latency: u32,
    /// Allocate one fresh processor. Call before entering the audio callback.
    pub create: fn() -> Box<dyn Effect>,
}

#[derive(Debug)]
enum Latency {
    Fixed,
    Rate(fn(f64) -> u32),
    Setup {
        index: usize,
        samples: fn(f32) -> u32,
    },
}

/// A normalized control. [Descriptor::display] converts its value for the host.
#[derive(Debug)]
pub struct Parameter {
    /// Host-facing control label.
    pub name: &'static str,
    /// Normalized value loaded by a new instance, between zero and one.
    pub default: f32,
    pub(crate) unit: &'static str,
    pub(crate) scale: Scale,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Scale {
    Normalized,
    Linear { min: f64, span: f64 },
    Curve(fn(f64) -> f64),
    Custom(fn(f64) -> f64, fn(&str) -> Option<f64>),
    Menu(Menu),
}

/// A menu and its exact bin boundaries, shared by the kernel and host.
#[derive(Debug, Clone, Copy)]
pub struct Menu {
    /// Host-visible choices in zero-based selector order.
    pub labels: &'static [&'static str],
    select: fn(f64, f64) -> usize,
}

impl Menu {
    /// Use the original VST bin boundaries, including the upper endpoint.
    ///
    /// # Panics
    /// Panics if fewer than two labels are supplied or any label is empty.
    pub const fn new(labels: &'static [&'static str]) -> Self {
        Self::with_selector(labels, |x, count| (x * (count - 0.001)) as usize)
    }

    /// Round a one-based `f32` index to the nearest integer as in the original AU.
    ///
    /// # Panics
    /// Panics if fewer than two labels are supplied or any label is empty.
    pub const fn indexed(labels: &'static [&'static str]) -> Self {
        Self::with_selector(labels, |x, count| {
            let raw = (1.0 + x * (count - 1.0)) as f32;
            (f64::from(raw) + 0.5).floor() as usize - 1
        })
    }

    /// Supply custom bin boundaries. The selector receives the normalized
    /// value and label count and must return a zero-based index into `labels`.
    ///
    /// # Panics
    /// Panics if fewer than two labels are supplied or any label is empty.
    pub const fn with_selector(
        labels: &'static [&'static str],
        select: fn(f64, f64) -> usize,
    ) -> Self {
        assert!(labels.len() >= 2);
        let mut i = 0;
        while i < labels.len() {
            assert!(!labels[i].is_empty());
            i += 1;
        }
        Self { labels, select }
    }

    /// Return the zero-based label index for a finite value in `0.0..=1.0`.
    pub fn index(self, value: f32) -> usize {
        (self.select)(f64::from(value), self.labels.len() as f64)
    }
}

impl Parameter {
    /// Create a continuous control with a normalized default and readout.
    ///
    /// # Panics
    /// Panics if `name` is empty or `default` is nonfinite or outside `0.0..=1.0`.
    pub const fn new(name: &'static str, default: f32) -> Self {
        assert!(!name.is_empty());
        assert!(default >= 0.0 && default <= 1.0);
        Self {
            name,
            default,
            unit: "",
            scale: Scale::Normalized,
        }
    }

    /// Set the suffix shown next to the value and accepted in text edits.
    pub const fn unit(self, unit: &'static str) -> Self {
        Self { unit, ..self }
    }

    /// Map the normalized endpoints to `min` and `max` with linear interpolation.
    ///
    /// # Panics
    /// Panics unless `max - min` is finite and positive.
    pub const fn linear(self, min: f64, max: f64) -> Self {
        let span = max - min;
        assert!(span.is_finite() && span > 0.0);
        Self {
            scale: Scale::Linear { min, span },
            ..self
        }
    }

    /// Monotonically increasing, possibly quantized. The host inverts the
    /// same function for text edits.
    pub const fn curve(self, curve: fn(f64) -> f64) -> Self {
        Self {
            scale: Scale::Curve(curve),
            ..self
        }
    }

    /// Pair a normalized-to-display mapping with a parser for the unitless text.
    /// Return a normalized value for valid edits and `None` for invalid edits.
    pub const fn custom(self, display: fn(f64) -> f64, parse: fn(&str) -> Option<f64>) -> Self {
        Self {
            scale: Scale::Custom(display, parse),
            ..self
        }
    }

    /// Display a named choice using the same selector as the kernel.
    pub const fn menu(self, menu: Menu) -> Self {
        Self {
            scale: Scale::Menu(menu),
            ..self
        }
    }

    /// Linear amplitude in [0, 1], including silence. Only parameters opting
    /// into this scale reference the logarithmic conversion functions.
    pub const fn decibels(self) -> Self {
        Self {
            unit: "dB",
            scale: Scale::Custom(
                |x| 20.0 * x.log10(),
                |text| {
                    if text.eq_ignore_ascii_case("-inf") {
                        return Some(0.0);
                    }
                    let value = text.parse::<f64>().ok()?;
                    (value.is_finite() && value <= 0.0).then(|| 10.0_f64.powf(value / 20.0))
                },
            ),
            ..self
        }
    }

    /// Convert a normalized control to its physical value or zero-based menu index.
    pub fn plain(&self, x: f64) -> f64 {
        match self.scale {
            Scale::Normalized => x,
            Scale::Linear { min, span } => x * span + min,
            Scale::Curve(curve) | Scale::Custom(curve, _) => curve(x),
            Scale::Menu(menu) => menu.index(x as f32) as f64,
        }
    }
}

impl Descriptor {
    /// Effect name shown in the host and used for the bundle and executable.
    pub fn plugin_name(&self) -> String {
        format!("{NAME_PREFIX}{}", self.name)
    }

    /// Match the case-sensitive catalog name with or without the `rs` prefix.
    pub fn matches_name(&self, name: &str) -> bool {
        name == self.name || name.strip_prefix(NAME_PREFIX) == Some(self.name)
    }

    /// Bind a stereo kernel to its controls in automation order. Supply the
    /// unprefixed name and a stable ID of `rs` followed by four printable ASCII bytes.
    ///
    /// # Panics
    /// Panics if `name` is empty or `id` has the wrong prefix, length or characters.
    pub const fn stereo<K: Kernel<N> + 'static, const N: usize>(
        name: &'static str,
        id: &'static str,
        params: &'static [Parameter; N],
    ) -> Self {
        let bytes = id.as_bytes();
        assert!(!name.is_empty());
        assert!(id.len() == 6 && bytes[0] == b'r' && bytes[1] == b's');
        let mut i = 2;
        while i < bytes.len() {
            assert!(bytes[i] >= 32 && bytes[i] <= 126);
            i += 1;
        }
        Self {
            name,
            id,
            parent: None,
            latency_source: Latency::Fixed,
            params,
            mono: false,
            latency: 0,
            create: make::<K, N>,
        }
    }

    /// Bind a mono kernel with independent state for each channel in a stereo host.
    /// The kernel must process only its first channel.
    ///
    /// # Panics
    /// Panics on an empty name or an invalid ID, as in [`Self::stereo`].
    pub const fn mono<K: Kernel<N> + 'static, const N: usize>(
        name: &'static str,
        id: &'static str,
        params: &'static [Parameter; N],
    ) -> Self {
        Self {
            mono: true,
            ..Self::stereo::<Dual<K>, N>(name, id, params)
        }
    }

    /// Identify the upstream effect by its unprefixed catalog name.
    ///
    /// # Panics
    /// Panics if `parent` is empty.
    pub const fn variant_of(mut self, parent: &'static str) -> Self {
        assert!(!parent.is_empty());
        self.parent = Some(parent);
        self
    }

    /// Set latency from a non-automatable menu at `index`. The callback takes
    /// its normalized value. Supply the delay in samples at the default setting
    /// as `nominal`.
    ///
    /// # Panics
    /// Panics if `index` is out of bounds or the selected control has no menu.
    pub const fn with_setup_latency(
        mut self,
        index: usize,
        samples: fn(f32) -> u32,
        nominal: u32,
    ) -> Self {
        assert!(index < self.params.len() && matches!(self.params[index].scale, Scale::Menu(_)));
        self.latency_source = Latency::Setup { index, samples };
        self.latency = nominal;
        self
    }

    /// Return the index of the control that changes latency, if present.
    ///
    /// This control cannot be automated. Update host delay compensation with
    /// [`Self::configured_latency`] when its value changes.
    pub fn setup_parameter(&self) -> Option<usize> {
        match self.latency_source {
            Latency::Setup { index, .. } => Some(index),
            _ => None,
        }
    }

    /// Return the delay in samples for the current controls and sample rate in Hz.
    ///
    /// If [`Self::setup_parameter`] returns an index, `value` supplies its
    /// normalized setting. Finite values are clamped to `0.0..=1.0` and
    /// nonfinite values select the factory default. Fixed and rate-dependent
    /// processors never call `value`.
    pub fn configured_latency(&self, rate: f64, value: impl FnOnce(usize) -> f32) -> u32 {
        match self.latency_source {
            Latency::Setup { index, samples } => {
                let normalized = value(index);
                samples(if normalized.is_finite() {
                    normalized.clamp(0.0, 1.0)
                } else {
                    self.params[index].default
                })
            }
            Latency::Rate(samples) => samples(rate),
            Latency::Fixed => self.latency,
        }
    }

    /// Return the maximum delay in samples across all settings at `rate` Hz.
    ///
    /// Reserve this many frames with [`crate::bypass::DryDelay::new`] at setup.
    pub fn max_latency_at(&self, rate: f64) -> u32 {
        if let Latency::Setup { index, samples } = self.latency_source {
            let steps = self.menu_steps(index);
            return (0..=steps)
                .map(|i| samples(i as f32 / steps as f32))
                .max()
                .unwrap_or(self.latency);
        }
        self.latency_at(rate)
    }

    /// Set the fixed processing delay in samples.
    pub const fn with_latency(mut self, samples: u32) -> Self {
        self.latency = samples;
        self
    }

    /// Calculate delay in samples from the sample rate in Hz. Supply the
    /// delay at 44.1 kHz as `nominal`.
    pub const fn with_rate_dependent_latency(
        mut self,
        samples: fn(f64) -> u32,
        nominal: u32,
    ) -> Self {
        self.latency = nominal;
        self.latency_source = Latency::Rate(samples);
        self
    }

    /// Delay in samples at the supplied rate in Hz with factory defaults.
    pub fn latency_at(&self, rate: f64) -> u32 {
        self.configured_latency(rate, |i| self.params[i].default)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Precision;

    #[derive(Default)]
    struct Passthrough;

    impl<const N: usize> Kernel<N> for Passthrough {
        fn render(&mut self, _: Precision, _: f64, _: &[f32; N], _: &mut [f64], _: &mut [f64]) {}
    }

    #[test]
    fn readouts_follow_parameters_across_effects_and_positions() {
        const GAIN: Parameter = Parameter::new("Gain", 0.5).linear(-12.0, 12.0).unit("dB");
        const MODE: Parameter = Parameter::new("Mode", 0.0).menu(Menu::new(&["Low", "High"]));
        // Exercise slots beyond the former 37-control display table.
        const MANY: [Parameter; 64] = {
            let mut params = [const { Parameter::new("Level", 0.5) }; 64];
            params[62] = MODE;
            params[63] = GAIN;
            params
        };
        let small = Descriptor::stereo::<Passthrough, _>("Small", "rssmll", &[GAIN, MODE]);
        let large = Descriptor::stereo::<Passthrough, _>("Large", "rslrge", &MANY);
        for (effect, gain, mode) in [(&small, 0, 1), (&large, 63, 62)] {
            assert_eq!(effect.unit(gain), "dB");
            assert_eq!(effect.display(gain, 0.75), "6");
            assert_eq!(effect.parse_display(gain, "6 dB"), Some(0.75));
            assert_eq!(effect.menu_steps(mode), 1);
            assert_eq!(effect.display(mode, 1.0), "High");
            assert_eq!(effect.parse_display(mode, "low"), Some(0.0));
        }
    }
}
