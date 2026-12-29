//! Static catalog metadata. The array length binds the processor's parameter
//! count to its controls so a host can never supply a stale declared count.
use crate::processor::{Dual, Effect, Kernel, MonoKernel, Single, activate, clock_rate, make};

/// Vendor shown in plug-in browsers for all formats.
pub const VENDOR: &str = "rsAirwindows";
const NAME_PREFIX: &str = "rs";

/// The host-facing description. Reading it never requires a processor factory.
#[derive(Debug)]
#[must_use]
pub struct Metadata {
    /// Canonical case-sensitive name for source lookups and stable bundle IDs.
    /// Use [Self::plugin_name] for display in the host.
    pub name: &'static str,
    /// Binary key for native class IDs and preset headers, computed at declaration.
    pub key: [u8; 8],
    /// Release number advertised by the plug-in in CLAP and VST3.
    pub version: &'static str,
    /// This plug-in's Audio Component version, packed as 0xMMMMmmDD.
    pub au_version: u32,
    /// Canonical name of the upstream parent for a fork-only variant.
    pub parent: Option<&'static str>,
    latency_source: Latency,
    tail: Option<fn(f64) -> u32>,
    /// Host controls in the order used by automation and saved sessions.
    pub params: &'static [Parameter],
    /// Whether the processor uses independent mono kernels for each channel.
    pub mono: bool,
    /// Latency reported to the host in samples at 44.1 kHz with factory defaults.
    /// Use [`Self::configured_latency`] for the current session.
    pub latency: u32,
}

/// Metadata bound to one effect's processor for use in its adapters.
#[derive(Debug)]
#[must_use]
pub struct Descriptor {
    /// The same definition compiled into the catalog and the plug-in.
    pub metadata: Metadata,
    /// Construct a processor without specifying a rate. The reference path
    /// evaluates conversion phases on demand. Prefer [Self::activate] when
    /// the sample rate is known. Construct either before the first callback.
    pub create: fn() -> Box<dyn Effect>,
    /// Allocate for a fixed host sample rate. Recreate on a rate change.
    /// Blocks supplied at another clock leave the input and state untouched.
    pub activate: fn(f64) -> Box<dyn Effect>,
}

/// Declare a plug-in's [`Descriptor`], enabled host entry points and processor tests.
///
/// Call once in the effect crate, for example
/// `airwindows_dsp::plugin!(stereo, State, metadata::METADATA);`.
/// Use `stereo` for [`Kernel`] or `mono` for [`MonoKernel`]. For `paired`, supply
/// the single-channel kernel first, then metadata and an independent
/// two-channel kernel sharing only controls and timing. The descriptor checks
/// the channel layout and parameter count at compile time. Each host feature
/// selects its own adapter. A mono AU processes one channel. VST3, CLAP and
/// the direct processor used by tests keep two independent channel histories.
/// The generated `DIRECT` entry binds the same kernel for direct processing.
/// The release number comes from the crate invoking this macro, so downstream
/// workspaces can stamp their own builds even when the adapters are dependencies.
/// Append `; clean = MyKernel` to specialize [direct::CleanKernel](crate::direct::CleanKernel).
/// Append `; editor = factory` to include a child view only in native builds.
#[macro_export]
macro_rules! plugin {
    ($layout:ident, $kernel:ty, $metadata:expr $(, $pair:ty)? $(; clean = $clean:ty)? $(; editor = $editor:path)? $(,)?) => {
        /// Host metadata and constructor for this processor.
        pub const DESCRIPTOR: $crate::Descriptor =
            $crate::Descriptor::$layout::<$kernel, $($pair,)? _>(($metadata).with_version(
                env!("CARGO_PKG_VERSION_MAJOR"),
                env!("CARGO_PKG_VERSION_MINOR"),
                env!("CARGO_PKG_VERSION_PATCH"),
            ));

        /// Direct Rust entry with the same metadata and processing kernel.
        pub const DIRECT: $crate::direct::Entry =
            $crate::plugin!(@entry $layout, $kernel $(, $clean)?);

        #[cfg(all(not(test), feature = "au", target_os = "macos"))]
        $crate::plugin!(@au $layout, $kernel, DESCRIPTOR.metadata $(, $editor)?);

        #[cfg(all(not(test), feature = "vst3"))]
        ::airwindows_vst3::export!(DESCRIPTOR $(, $editor)?);

        #[cfg(all(not(test), feature = "clap"))]
        ::airwindows_clap::export!(DESCRIPTOR $(, $editor)?);

        #[cfg(test)]
        ::airwindows_validation::processor_tests!(DESCRIPTOR);
    };
    (@entry $layout:ident, $kernel:ty, $clean:ty) => {
        $crate::direct::Entry::new(&DESCRIPTOR).with_clean::<$clean, _>()
    };
    (@entry stereo, $kernel:ty) => {
        $crate::direct::Entry::standard::<$kernel, _>(&DESCRIPTOR)
    };
    // The paired fast path shares one control clock. Bind the underlying
    // mono kernel twice so the two control streams can move independently.
    (@entry $layout:ident, $kernel:ty) => {
        $crate::direct::Entry::standard::<$crate::Dual<$kernel>, _>(&DESCRIPTOR)
    };
    (@au stereo, $kernel:ty, $metadata:expr $(, $editor:path)?) => {
        ::airwindows_au::export!(DESCRIPTOR $(, $editor)?);
    };
    (@au paired, $kernel:ty, $metadata:expr $(, $editor:path)?) => {
        $crate::plugin!(@au mono, $kernel, $metadata $(, $editor)?);
    };
    (@au mono, $kernel:ty, $metadata:expr $(, $editor:path)?) => {
        const AU_DESCRIPTOR: $crate::Descriptor =
            $crate::Descriptor::mono_unit::<$kernel, _>($metadata);
        ::airwindows_au::export!(AU_DESCRIPTOR $(, $editor)?);
    };
}

impl std::ops::Deref for Descriptor {
    type Target = Metadata;

    fn deref(&self) -> &Metadata {
        &self.metadata
    }
}

impl Descriptor {
    /// Bind a stereo signal chain. Evaluate in a constant so mismatches fail at build time.
    ///
    /// # Panics
    /// Panics if the layout or parameter count disagrees with the kernel.
    pub const fn stereo<K: Kernel<N> + 'static, const N: usize>(metadata: Metadata) -> Self {
        assert!(!metadata.mono, "a stereo kernel needs stereo metadata");
        assert!(
            metadata.params.len() == N,
            "parameter count does not match the kernel"
        );
        Self {
            metadata,
            create: make::<K, N>,
            activate: activate::<K, N>,
        }
    }

    /// Bind a mono signal chain with independent state for the two channels.
    ///
    /// # Panics
    /// Panics if the layout or parameter count disagrees with the kernel.
    pub const fn mono<K: MonoKernel<N> + 'static, const N: usize>(metadata: Metadata) -> Self {
        assert!(metadata.mono, "a mono kernel needs mono metadata");
        assert!(
            metadata.params.len() == N,
            "parameter count does not match the kernel"
        );
        Self {
            metadata,
            create: make::<Dual<K>, N>,
            activate: activate::<Dual<K>, N>,
        }
    }

    /// Use the same controls and clock for two independent mono channels.
    /// Audio Units retain the original single-channel kernel.
    ///
    /// # Panics
    /// Panics if the channel layout or parameter count disagrees.
    pub const fn paired<K: MonoKernel<N> + 'static, P: Kernel<N> + 'static, const N: usize>(
        metadata: Metadata,
    ) -> Self {
        let mut unit = Self::mono::<K, N>(metadata);
        unit.create = make::<P, N>;
        unit.activate = activate::<P, N>;
        unit
    }

    /// A mono Audio Unit has a single channel. Keep the two independent
    /// histories in the direct processor and VST3, which both render stereo.
    #[doc(hidden)]
    pub const fn mono_unit<K: MonoKernel<N> + 'static, const N: usize>(metadata: Metadata) -> Self {
        let mut unit = Self::mono::<K, N>(metadata);
        unit.create = make::<Single<K>, N>;
        unit.activate = activate::<Single<K>, N>;
        unit
    }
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

/// A normalized control. [Metadata::display] converts its value for the host.
#[derive(Debug)]
#[must_use]
pub struct Parameter {
    /// Host-facing control label.
    pub name: &'static str,
    /// Compact title for hosts with a separate short label field.
    pub short_name: &'static str,
    /// Normalized value loaded by a new instance, between zero and one.
    pub default: f32,
    pub(crate) unit: &'static str,
    pub(crate) scale: Scale,
    clap_range: Option<(f64, f64)>,
    legacy_port_unit: Option<&'static str>,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Scale {
    Normalized,
    Linear { min: f64, span: f64 },
    Curve(fn(f64) -> f64),
    Gain { maximum: f64, exponent: f64 },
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
    /// value and label count. It must be nondecreasing and return a
    /// zero-based index into `labels`, with a reachable bin for each label.
    ///
    /// # Panics
    /// Panics if fewer than two labels are supplied or any label is empty.
    pub const fn with_selector(
        labels: &'static [&'static str],
        select: fn(f64, f64) -> usize,
    ) -> Self {
        assert!(labels.len() >= 2, "a menu requires at least two choices");
        let mut i = 0;
        while i < labels.len() {
            assert!(!labels[i].is_empty(), "menu labels cannot be empty");
            i += 1;
        }
        Self { labels, select }
    }

    /// Select a zero-based label index. Clamp values outside the normalized
    /// range to the nearest endpoint and treat NaN as zero.
    pub fn index(self, value: f32) -> usize {
        let value = if value.is_nan() {
            0.0
        } else {
            value.clamp(0.0, 1.0)
        };
        let count = self.labels.len();
        // The public labels slice can be replaced after construction.
        if count < 2 {
            return 0;
        }
        (self.select)(f64::from(value), count as f64).min(count - 1)
    }

    /// Preserve the host's evenly spaced values whenever they select
    /// the right bin. A custom menu may use much narrower intervals.
    pub(crate) fn normalized(self, choice: usize) -> Option<f64> {
        if choice >= self.labels.len() || self.labels.len() < 2 {
            return None;
        }
        let standard = choice as f64 / (self.labels.len() - 1) as f64;
        if self.index(standard as f32) == choice {
            return Some(standard);
        }
        self.find_bin(choice)
    }

    fn find_bin(self, choice: usize) -> Option<f64> {
        // Search the actual f32 controls. Positive IEEE bit patterns
        // are ordered, even for bins only one representable value wide.
        let mut low = 0_u32;
        let mut high = 1.0_f32.to_bits();
        while low < high {
            let mid = low.midpoint(high);
            let x = f32::from_bits(mid);
            match self.index(x).cmp(&choice) {
                std::cmp::Ordering::Equal => return Some(f64::from(x)),
                std::cmp::Ordering::Less => low = mid + 1,
                std::cmp::Ordering::Greater => high = mid,
            }
        }
        let x = f32::from_bits(low);
        (self.index(x) == choice).then_some(f64::from(x))
    }
}

impl Parameter {
    /// Create a continuous control with a normalized default and readout.
    ///
    /// # Panics
    /// Panics if `name` is empty or `default` is nonfinite or outside `0.0..=1.0`.
    pub const fn new(name: &'static str, default: f32) -> Self {
        assert!(!name.is_empty(), "a parameter needs a name");
        assert!(
            default >= 0.0 && default <= 1.0,
            "the default must be normalized"
        );
        Self {
            name,
            short_name: name,
            default,
            unit: "",
            scale: Scale::Normalized,
            clap_range: None,
            legacy_port_unit: None,
        }
    }

    /// Supply a shorter title when the full control name is long.
    ///
    /// # Panics
    /// Panics if the short title is empty.
    pub const fn short(self, short_name: &'static str) -> Self {
        assert!(!short_name.is_empty(), "a short title cannot be empty");
        Self { short_name, ..self }
    }

    /// Display unipolar knob travel from 0% to 100%. The default is normalized.
    /// Use a physical unit instead when the processor has a fixed calibration.
    ///
    /// # Panics
    /// Panics for an invalid name or default, as in [Self::new].
    pub const fn percent(name: &'static str, default: f32) -> Self {
        Self::new(name, default).linear(0.0, 100.0).unit("%")
    }

    /// Display a percentage with zero at the center detent.
    pub const fn bipolar_percent(self) -> Self {
        self.linear(-100.0, 100.0).unit("%")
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
        assert!(
            span.is_finite() && span > 0.0,
            "linear bounds must have a positive finite span"
        );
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

    /// Display a linear amplitude from silence to unity in decibels.
    pub const fn decibels(self) -> Self {
        self.gain_db(1.0, 1.0)
    }

    /// Display the amplitude multiplier `maximum * x.powf(exponent)` in dB.
    /// Use only for a known gain stage. Zero is silence (`-inf`).
    ///
    /// # Panics
    /// Panics unless both arguments are positive and finite.
    pub const fn gain_db(self, maximum: f64, exponent: f64) -> Self {
        assert!(maximum.is_finite() && maximum > 0.0, "invalid maximum gain");
        assert!(
            exponent.is_finite() && exponent > 0.0,
            "invalid gain exponent"
        );
        Self {
            unit: "dB",
            scale: Scale::Gain { maximum, exponent },
            ..self
        }
    }

    /// Physical endpoints of a control declared with [Self::linear].
    /// Hosts with a continuous linear port can use these values and its
    /// displayed unit. Menus and nonlinear readouts need their own mapping.
    #[must_use]
    pub const fn linear_range(&self) -> Option<(f64, f64)> {
        match self.scale {
            Scale::Linear { min, span } => Some((min, min + span)),
            _ => None,
        }
    }

    /// Preserve the numeric CLAP event range of an existing parameter
    /// when correcting the physical calibration of its displayed value.
    ///
    /// # Panics
    /// Panics unless the original range has a finite, positive span.
    pub const fn with_clap_range(mut self, min: f64, max: f64) -> Self {
        assert!((max - min).is_finite() && max > min);
        self.clap_range = Some((min, max - min));
        self
    }

    /// Keep the saved CLAP event and LV2 port ranges together when the
    /// displayed units change. The LV2 manifest labels the legacy scale.
    ///
    /// # Panics
    /// Panics for an invalid span or a nonlinear display.
    pub const fn with_port_range(mut self, min: f64, max: f64, unit: &'static str) -> Self {
        assert!(self.linear_range().is_some());
        self.legacy_port_unit = Some(unit);
        self.with_clap_range(min, max)
    }

    /// Linear control port endpoints and unit, including any saved LV2 scale.
    pub const fn lv2_range(&self) -> Option<(f64, f64, &'static str)> {
        if let (Some((min, span)), Some(unit)) = (self.clap_range, self.legacy_port_unit) {
            return Some((min, min + span, unit));
        }
        match self.linear_range() {
            Some((min, max)) => Some((min, max, self.unit)),
            None => None,
        }
    }

    /// Plain automation value for CLAP. Linear
    /// ranges and menus have a direct inverse. Keep the full travel for
    /// nonlinear readouts, which may have plateaus or infinite endpoints.
    pub fn host_value(&self, normalized: f64) -> f64 {
        let x = normalized.clamp(0.0, 1.0);
        if let Some((min, span)) = self.clap_range {
            return x * span + min;
        }
        match self.scale {
            Scale::Linear { .. } | Scale::Menu(_) => self.plain(x),
            _ => x,
        }
    }

    /// Convert a host value to the processor's normalized control. Menu
    /// indices truncate as required by CLAP.
    pub fn normalize_host_value(&self, value: f64) -> Option<f64> {
        if !value.is_finite() {
            return None;
        }
        if let Some((min, span)) = self.clap_range {
            return Some(((value - min) / span).clamp(0., 1.));
        }
        let x = match self.scale {
            Scale::Linear { min, span } => (value - min) / span,
            Scale::Menu(menu) => {
                return menu.normalized((value as usize).min(menu.labels.len().saturating_sub(1)));
            }
            _ => value,
        };
        Some(x.clamp(0.0, 1.0))
    }

    /// Convert a normalized control to its physical value or zero-based menu index.
    pub fn plain(&self, x: f64) -> f64 {
        match self.scale {
            Scale::Normalized => x,
            Scale::Gain { maximum, exponent } => 20.0 * (maximum * x.powf(exponent)).log10(),
            Scale::Linear { min, span } => x * span + min,
            Scale::Curve(curve) | Scale::Custom(curve, _) => curve(x),
            Scale::Menu(menu) => menu.index(x as f32) as f64,
        }
    }
}

impl Metadata {
    /// Effect name shown in the host and used for the bundle and executable.
    pub fn plugin_name(&self) -> String {
        format!("{NAME_PREFIX}{}", self.name)
    }

    /// Match the case-sensitive catalog name with or without the `rs` prefix.
    pub fn matches_name(&self, name: &str) -> bool {
        name == self.name || name.strip_prefix(NAME_PREFIX) == Some(self.name)
    }

    /// Describe a stereo effect with controls in automation order. The stable,
    /// case-sensitive name identifies the effect independently of catalog order.
    ///
    /// # Panics
    /// Panics if `name` is empty or contains a character outside ASCII letters,
    /// digits and hyphens.
    pub const fn stereo<const N: usize>(
        name: &'static str,
        params: &'static [Parameter; N],
    ) -> Self {
        Self {
            name,
            key: crate::identity::key(name),
            version: env!("CARGO_PKG_VERSION_MAJOR"),
            au_version: Self::AU_VERSION,
            parent: None,
            latency_source: Latency::Fixed,
            tail: None,
            params,
            mono: false,
            latency: 0,
        }
    }

    /// Describe a mono effect with independent state for each channel in a stereo host.
    ///
    /// # Panics
    /// Panics on an invalid name, as in [`Self::stereo`].
    pub const fn mono<const N: usize>(name: &'static str, params: &'static [Parameter; N]) -> Self {
        Self {
            mono: true,
            ..Self::stereo(name, params)
        }
    }

    /// Identify the upstream effect by its unprefixed catalog name.
    ///
    /// # Panics
    /// Panics if `parent` is empty.
    pub const fn variant_of(mut self, parent: &'static str) -> Self {
        assert!(!parent.is_empty(), "a variant needs a parent name");
        self.parent = Some(parent);
        self
    }

    /// Set latency from a non-automatable menu at `index`. The callback takes
    /// normalized value and must give the same delay throughout each choice’s
    /// bin. Supply the delay in samples at the default setting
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
        assert!(
            index < self.params.len() && matches!(self.params[index].scale, Scale::Menu(_)),
            "latency must reference an existing setup menu"
        );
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

    /// Return the latency to report to the host in samples for the current controls and rate in Hz.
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
            Latency::Rate(samples) => samples(clock_rate(rate)),
            Latency::Fixed => self.latency,
        }
    }

    /// Return the maximum reported latency in samples across all settings at `rate` Hz.
    ///
    /// Reserve this many frames with [`crate::bypass::DryDelay::new`] at setup.
    pub fn max_latency_at(&self, rate: f64) -> u32 {
        if let Latency::Setup { index, samples } = self.latency_source {
            let steps = self.menu_steps(index);
            return (0..=steps)
                .filter_map(|i| self.menu_value(index, i))
                .map(|x| samples(x as f32))
                .max()
                .unwrap_or(self.latency);
        }
        self.latency_at(rate)
    }

    /// Declare a conservative upper bound on the number of output frames
    /// after input ends, including any delayed dry signal. Use zero for
    /// memoryless routing. Leave generators and unbounded tails unspecified.
    pub const fn with_tail(mut self, frames: fn(f64) -> u32) -> Self {
        self.tail = Some(frames);
        self
    }

    /// Bounded tail length at the supplied sample rate, if known.
    pub fn tail_at(&self, rate: f64) -> Option<u32> {
        self.tail.map(|frames| frames(clock_rate(rate)))
    }

    /// Set the fixed delay in samples, replacing any rate or setup rule.
    pub const fn with_latency(mut self, samples: u32) -> Self {
        self.latency_source = Latency::Fixed;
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

    /// Reported latency in samples at the supplied rate in Hz with factory defaults.
    pub fn latency_at(&self, rate: f64) -> u32 {
        self.configured_latency(rate, |i| self.params[i].default)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UNEVEN: Menu = Menu::with_selector(&["Slow", "Lookahead", "Fast"], |x, _| {
        if x < 0.8 {
            0
        } else if x < 0.9 {
            1
        } else {
            2
        }
    });
    const DELAY: Metadata =
        Metadata::stereo("Example", &[Parameter::new("Mode", 0.0).menu(UNEVEN)])
            .with_setup_latency(0, |x| [0, 32, 4][UNEVEN.index(x)], 0);

    #[test]
    fn fixed_latency_replaces_the_previous_source() {
        let variable = DELAY.with_rate_dependent_latency(|_| 99, 99);
        for previous in [DELAY, variable] {
            let fixed = previous.with_latency(7);
            assert_eq!(fixed.latency_at(96_000.0), 7);
            assert_eq!(fixed.setup_parameter(), None);
            assert_eq!(fixed.max_latency_at(96_000.0), 7);
            assert_eq!(
                fixed.configured_latency(96_000.0, |_| panic!("fixed latency asked for a control")),
                7
            );
        }
    }

    #[test]
    fn latency_reservation_includes_narrow_custom_menu_bins() {
        assert_eq!(DELAY.configured_latency(44_100.0, |_| 0.85), 32);
        assert_eq!(DELAY.max_latency_at(44_100.0), 32);
    }

    #[test]
    fn menu_edits_select_the_displayed_choice() {
        let x = DELAY.parse_display(0, "Lookahead").expect("middle choice");
        assert_eq!(DELAY.display(0, x), "Lookahead");
    }

    #[test]
    fn indexed_menus_keep_bad_inputs_in_bounds() {
        let menu = Menu::indexed(&["Low", "High"]);
        for x in [f32::NEG_INFINITY, -1.0, f32::NAN] {
            assert_eq!(menu.index(x), 0);
        }
        assert_eq!(menu.index(2.0), 1);
        let mut empty = menu;
        empty.labels = &[];
        assert_eq!(empty.index(1.0), 0);
    }

    #[test]
    fn invalid_custom_control_results_never_reach_the_host() {
        const DESC: Metadata = Metadata::stereo(
            "Custom",
            &[Parameter::new("Value", 0.0).custom(|x| x, |s| s.parse().ok())],
        );
        assert_eq!(DESC.parse_display(0, "0.4"), Some(0.4));
        for text in ["nan", "inf", "1.5", "-0.25"] {
            assert_eq!(DESC.parse_display(0, text), None, "accepted {text}");
        }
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
        let small = Metadata::stereo("Small", &[GAIN, MODE]);
        let large = Metadata::stereo("Large", &MANY);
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
