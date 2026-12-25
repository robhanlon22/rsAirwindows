//! Checked processing at a fixed graph rate. Use `airwindows-processors` to link kernels.
//!
//! Each instance owns its history. Prepare and drop it off the audio thread.
//! Shared controls follow the descriptor's parameter order and normalized ranges.

use crate::{Descriptor, Effect, Kernel, processor::clock_rate, resample::GraphClock};
use std::{fmt, ops::RangeInclusive};

/// Processing policy chosen once at preparation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Mode {
    /// The plug-in's double path, including its ramps, noise and block semantics.
    Plugin,
    /// Frame updates without incidental input excitation or output dither.
    /// Intentional noise, including dither effects, remains part of the sound.
    Clean,
    /// Clean processing with a repeatable, instance-local random sequence.
    Seeded(u32),
}

/// One normalized setting per parameter, held for the duration of this call.
/// Keep `entry.descriptor().setup_parameter()` stable between compensation
/// updates. Other controls can change each frame. Clean and seeded modes
/// preserve block-split equivalence, including any internal kernel smoothing.
/// Plug-in mode retains the original callback-dependent behavior.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Controls<'a> {
    /// Both channels use the same settings.
    Shared(&'a [f32]),
    /// Each parameter has a left and right setting. Setup menus must agree.
    Independent(&'a [[f32; 2]]),
}

impl<'a> Controls<'a> {
    fn validate(
        self,
        descriptor: &crate::Metadata,
        independent: bool,
    ) -> Result<(&'a [f32], Option<f32>), Error> {
        let expected = descriptor.params.len();
        let (actual, values) = match self {
            Controls::Shared(p) => (p.len(), p),
            Controls::Independent(_) if !independent => {
                return Err(Error::IndependentUnavailable);
            }
            Controls::Independent(p) => (p.len(), p.as_flattened()),
        };
        if actual != expected {
            return Err(Error::ControlCount { expected, actual });
        }
        if !values.iter().all(|x| x.is_finite()) {
            return Err(Error::NonFiniteControl);
        }
        let setup = match (descriptor.setup_parameter(), self) {
            (None, _) => None,
            (Some(i), Self::Shared(p)) => Some(p[i]),
            (Some(i), Self::Independent(p)) if p[i][0] == p[i][1] => Some(p[i][0]),
            (Some(_), Self::Independent(_)) => return Err(Error::IndependentUnavailable),
        };
        Ok((values, setup))
    }
}

/// A request rejected before it could modify audio or history.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The processor only implements its plug-in path.
    CleanUnavailable,
    /// The processor has no seedable clean path.
    SeedUnavailable,
    /// This path requires one shared setting per parameter.
    IndependentUnavailable,
    /// The rate is nonfinite or outside [Entry::rates].
    UnsupportedRate,
    /// The left and right channel lengths differ.
    ChannelLengths,
    /// The controls do not match the descriptor.
    ControlCount {
        /// Number of parameters in the descriptor.
        expected: usize,
        /// Number of settings supplied.
        actual: usize,
    },
    /// A control contains NaN or infinity.
    NonFiniteControl,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CleanUnavailable => f.write_str("clean processing is unavailable"),
            Self::SeedUnavailable => f.write_str("seeded processing is unavailable"),
            Self::IndependentUnavailable => f.write_str("this mode requires shared controls"),
            Self::UnsupportedRate => f.write_str("unsupported sample rate"),
            Self::ChannelLengths => f.write_str("channel lengths differ"),
            Self::ControlCount { expected, actual } => {
                write!(f, "expected {expected} controls, received {actual}")
            }
            Self::NonFiniteControl => f.write_str("controls must be finite"),
        }
    }
}

impl std::error::Error for Error {}

/// A plug-in descriptor and its optional frame processing capabilities.
#[derive(Debug)]
pub struct Entry {
    descriptor: &'static Descriptor,
    clean: Option<Clean>,
}

#[derive(Debug)]
struct Clean {
    clock: Clock,
    seeded: bool,
    independent: bool,
    source: bool,
    dry: Option<(usize, f32)>,
    prepare: fn(&Setup) -> (Box<dyn Render>, u32),
}

#[derive(Clone, Copy, Debug)]
enum Clock {
    Native(f64),
    ConvertBelow44100,
}

impl Clock {
    fn minimum(self) -> f64 {
        match self {
            Self::Native(rate) => rate,
            Self::ConvertBelow44100 => 8000.,
        }
    }
}

struct Setup {
    rate: f64,
    activation: f64,
    descriptor: &'static Descriptor,
    seed: Option<u32>,
    dry: Option<(usize, f32)>,
}

impl Entry {
    #[doc(hidden)]
    pub const fn standard<K: Kernel<N> + 'static, const N: usize>(
        descriptor: &'static Descriptor,
    ) -> Self {
        let entry = Self::new(descriptor);
        #[cfg(feature = "direct")]
        let entry = entry.with_clean::<Standard<K>, N>();
        entry
    }

    /// Bind a standard plug-in path. Normally called by [crate::plugin!].
    pub const fn new(descriptor: &'static Descriptor) -> Self {
        Self {
            descriptor,
            clean: None,
        }
    }

    /// Bind a clean frame kernel with the same control order and latency.
    ///
    /// # Panics
    /// Fails at compile time in [crate::plugin!] for mismatched parameter
    /// counts or a minimum rate outside the supported graph range.
    #[must_use]
    pub const fn with_clean<K: CleanKernel<N>, const N: usize>(mut self) -> Self {
        assert!(
            self.descriptor.metadata.params.len() == N,
            "clean parameter count mismatch"
        );
        assert!(
            K::MIN_RATE >= 8000. && K::MIN_RATE <= 192000.,
            "invalid clean clock range"
        );
        self.clean = Some(Clean {
            clock: Clock::Native(K::MIN_RATE),
            seeded: K::SEEDED,
            independent: K::INDEPENDENT,
            source: false,
            dry: K::DRY,
            prepare: Frames::<K, N>::prepare,
        });
        self
    }

    #[doc(hidden)]
    #[must_use]
    pub const fn with_seed(mut self) -> Self {
        self.clean.as_mut().expect("missing clean kernel").seeded = true;
        self
    }

    #[doc(hidden)]
    #[must_use]
    pub const fn with_source(mut self) -> Self {
        self.clean.as_mut().expect("missing clean kernel").source = true;
        self
    }

    #[doc(hidden)]
    #[must_use]
    pub const fn with_conversion(mut self) -> Self {
        let clean = self.clean.as_mut().expect("missing clean kernel");
        if let Clock::Native(minimum) = clean.clock {
            assert!(minimum == 44100. || minimum == 8000.);
            if minimum == 44100. {
                clean.clock = Clock::ConvertBelow44100;
            }
        }
        self
    }

    #[doc(hidden)]
    #[must_use]
    pub const fn at_graph_rate(mut self) -> Self {
        self.clean.as_mut().expect("missing clean kernel").clock = Clock::Native(8000.);
        self
    }

    #[doc(hidden)]
    #[must_use]
    pub const fn with_dry(mut self, index: usize, value: f32) -> Self {
        assert!(index < self.descriptor.metadata.params.len() && value >= 0. && value <= 1.);
        self.clean.as_mut().expect("missing clean kernel").dry = Some((index, value));
        self
    }

    /// Shared metadata, latency rules and original plug-in constructors.
    pub fn descriptor(&self) -> &'static Descriptor {
        self.descriptor
    }

    /// Whether the clean processor can intentionally produce a signal
    /// from silence after reset. This says nothing about stored tails.
    #[must_use]
    pub fn may_generate(&self) -> bool {
        self.clean.as_ref().is_some_and(|c| c.source)
    }

    /// Parameter index and normalized value selecting exact, aligned dry
    /// audio in clean and seeded modes, if the processor offers that control.
    #[must_use]
    pub fn dry_setting(&self) -> Option<(usize, f32)> {
        self.clean.as_ref()?.dry
    }

    /// Whether this mode accepts [Controls::Independent].
    #[must_use]
    pub fn supports_independent(&self, mode: Mode) -> bool {
        mode != Mode::Plugin
            && self.clean.as_ref().is_some_and(|clean| clean.independent)
            && self.rates(mode).is_ok()
    }

    fn clock(&self, mode: Mode) -> Result<Clock, Error> {
        match mode {
            Mode::Plugin => Ok(Clock::Native(44_100.)),
            Mode::Clean => self
                .clean
                .as_ref()
                .map(|c| c.clock)
                .ok_or(Error::CleanUnavailable),
            Mode::Seeded(_) => self
                .clean
                .as_ref()
                .filter(|c| c.seeded)
                .map(|c| c.clock)
                .ok_or(Error::SeedUnavailable),
        }
    }

    /// Supported sample rates in Hz, including fractional rates.
    ///
    /// # Errors
    /// Returns an error if the requested processing policy is unavailable.
    pub fn rates(&self, mode: Mode) -> Result<RangeInclusive<f64>, Error> {
        Ok(self.clock(mode)?.minimum()..=192_000.)
    }

    /// Rate passed to the kernel. Below 44.1 kHz this can include a graph
    /// converter. The processor's own internal design clocks are unchanged.
    ///
    /// # Errors
    /// Rejects unsupported modes and rates as in [Self::prepare].
    pub fn activation_rate(&self, rate: f64, mode: Mode) -> Result<f64, Error> {
        let clock = self.clock(mode)?;
        if !(clock.minimum()..=192_000.).contains(&rate) {
            return Err(Error::UnsupportedRate);
        }
        let rate = clock_rate(rate);
        Ok(match clock {
            Clock::Native(_) => rate,
            Clock::ConvertBelow44100 => rate.max(44100.),
        })
    }

    /// Compensation in graph frames at factory defaults, without allocating.
    /// Includes conversion below 44.1 kHz. Matches [Processor::latency_frames]
    /// immediately after preparation or reset.
    ///
    /// # Errors
    /// Rejects unsupported modes and rates as in [Self::prepare].
    pub fn latency_frames(&self, rate: f64, mode: Mode) -> Result<u32, Error> {
        self.graph_latency(rate, mode, None)
    }

    /// Compensation in graph frames after a nonempty call with these controls.
    /// Validates the full slice without allocating. Only the parameter identified
    /// by `entry.descriptor().setup_parameter()` can change compensation at a
    /// fixed rate and mode. Keep it stable while rendering a compensated graph.
    ///
    /// # Errors
    /// Rejects unsupported modes and rates as in [Self::prepare] and invalid
    /// controls as in [Processor::process].
    pub fn configured_latency_frames(
        &self,
        rate: f64,
        mode: Mode,
        controls: Controls<'_>,
    ) -> Result<u32, Error> {
        self.graph_latency(rate, mode, Some(controls))
    }

    fn graph_latency(
        &self,
        rate: f64,
        mode: Mode,
        controls: Option<Controls<'_>>,
    ) -> Result<u32, Error> {
        let activation = self.activation_rate(rate, mode)?;
        let rate = clock_rate(rate);
        let setup = if let Some(settings) = controls {
            let (_, setup) = settings.validate(self.descriptor, self.supports_independent(mode))?;
            setup
        } else {
            None
        };
        let delay = match setup {
            None => self.descriptor.latency_at(activation),
            Some(value) => self.descriptor.configured_latency(activation, |_| value),
        };
        Ok(if rate < activation {
            crate::resample::graph_delay(rate, delay).0
        } else {
            delay
        })
    }

    /// Allocate a processor for one rate in Hz. Recreate it for a rate change.
    ///
    /// # Errors
    /// Rejects unavailable modes and rates outside [Self::rates].
    pub fn prepare(&self, rate: f64, mode: Mode) -> Result<Processor, Error> {
        let activation = self.activation_rate(rate, mode)?;
        let rate = clock_rate(rate);
        let (backend, latency) = match mode {
            Mode::Plugin => (
                Backend::Plugin((self.descriptor.activate)(rate)),
                self.descriptor.latency_at(rate),
            ),
            Mode::Clean | Mode::Seeded(_) => {
                let seed = if let Mode::Seeded(value) = mode {
                    Some(value)
                } else {
                    None
                };
                let clean = self.clean.as_ref().ok_or(Error::CleanUnavailable)?;
                let value = seed.unwrap_or_default();
                let setup = Setup {
                    rate,
                    activation,
                    descriptor: self.descriptor,
                    seed,
                    dry: clean.dry,
                };
                let (render, delay) = crate::noise::clean(value, || (clean.prepare)(&setup));
                (
                    Backend::Clean {
                        render,
                        seed: value,
                    },
                    delay,
                )
            }
        };
        Ok(Processor {
            descriptor: self.descriptor,
            rate,
            independent: self.supports_independent(mode),
            latency,
            backend,
        })
    }
}

/// A fixed-rate stereo processor. Processing and reset reuse the prepared storage.
pub struct Processor {
    descriptor: &'static Descriptor,
    rate: f64,
    independent: bool,
    latency: u32,
    backend: Backend,
}

enum Backend {
    Plugin(Box<dyn Effect>),
    Clean { render: Box<dyn Render>, seed: u32 },
}

impl fmt::Debug for Processor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Processor")
            .field("name", &self.descriptor.name)
            .field("rate", &self.rate)
            .field("latency", &self.latency)
            .finish_non_exhaustive()
    }
}

impl Processor {
    /// Compensation in graph frames. Setup menus use their default until
    /// the first nonempty block, then the most recently processed setting.
    #[must_use]
    pub fn latency_frames(&self) -> u32 {
        self.latency
    }

    /// Clear all history and restart modulation at the original seed.
    pub fn reset(&mut self) {
        match &mut self.backend {
            Backend::Plugin(plugin) => plugin.reset(),
            Backend::Clean { render, seed } => crate::noise::clean(*seed, || render.reset()),
        }
        if self.descriptor.setup_parameter().is_some() {
            self.latency = self.descriptor.latency_at(self.rate);
        }
    }

    /// Process a stereo frame. In plug-in mode this is a one-frame callback.
    ///
    /// # Errors
    /// As in [Self::process], invalid controls leave history untouched.
    pub fn process_frame(
        &mut self,
        [l, r]: [f64; 2],
        controls: Controls<'_>,
    ) -> Result<[f64; 2], Error> {
        let (mut left, mut right) = ([l], [r]);
        self.process(controls, &mut left, &mut right)?;
        Ok([left[0], right[0]])
    }

    /// Replace a stereo block in place. Finite controls are clamped to 0..=1.
    /// Empty buffers leave history untouched. Clean processing gives identical
    /// results across arbitrary splits with the same control timeline.
    ///
    /// # Errors
    /// Rejects unequal channel lengths, unsupported independent control,
    /// wrong parameter counts and nonfinite settings before any changes.
    pub fn process(
        &mut self,
        controls: Controls<'_>,
        left: &mut [f64],
        right: &mut [f64],
    ) -> Result<(), Error> {
        if left.len() != right.len() {
            return Err(Error::ChannelLengths);
        }
        let (values, setup) = controls.validate(self.descriptor, self.independent)?;
        if left.is_empty() {
            return Ok(());
        }
        if let Some(value) = setup {
            self.latency = self.descriptor.configured_latency(self.rate, |_| value);
        }
        match &mut self.backend {
            Backend::Plugin(plugin) => plugin.process(self.rate, values, left, right),
            Backend::Clean { render, seed } => {
                crate::noise::clean(*seed, || render.process(controls, left, right));
            }
        }
        Ok(())
    }
}

/// Kernel-side extension for frame updates without incidental noise.
/// Implementations share their signal stages with the plug-in, retain all
/// storage across reset, and report the same latency as their descriptor.
pub trait CleanKernel<const N: usize>: Send + 'static {
    /// Lowest supported graph rate in Hz.
    const MIN_RATE: f64 = 44_100.;
    /// Whether callers can seed modulation.
    const SEEDED: bool = false;
    /// Whether each channel can take its own settings.
    const INDEPENDENT: bool = false;
    /// Exact dry endpoint handled internally by this kernel, if any.
    const DRY: Option<(usize, f32)> = None;

    /// Allocate state at the checked graph rate.
    fn prepare(rate: f64, seed: Option<u32>) -> Self;
    /// Restore prepared state in place.
    fn reset(&mut self);
    /// Advance one graph frame using checked and normalized controls.
    fn frame(&mut self, input: [f64; 2], controls: &[[f32; 2]; N]) -> [f64; 2];
}

#[cfg(feature = "direct")]
struct Standard<K>(K, f64);

#[cfg(feature = "direct")]
impl<K: Kernel<N> + 'static, const N: usize> CleanKernel<N> for Standard<K> {
    const INDEPENDENT: bool = K::INDEPENDENT_CONTROLS;

    fn prepare(rate: f64, _: Option<u32>) -> Self {
        Self(K::prepared(crate::Preparation(rate)), rate)
    }

    fn reset(&mut self) {
        self.0.reset();
    }

    fn frame(&mut self, input: [f64; 2], controls: &[[f32; 2]; N]) -> [f64; 2] {
        self.0.render_graph_frame(self.1, input, controls)
    }
}

trait Render: Send {
    fn reset(&mut self);
    fn process(&mut self, controls: Controls<'_>, left: &mut [f64], right: &mut [f64]);
}

struct Frames<K, const N: usize> {
    kernel: K,
    clock: Option<Box<GraphClock<N>>>,
    dry: Option<Dry>,
}

impl<K: CleanKernel<N>, const N: usize> Frames<K, N> {
    fn prepare(setup: &Setup) -> (Box<dyn Render>, u32) {
        let inner = setup.activation;
        let delay = setup.descriptor.latency_at(inner);
        let (clock, delay) = if setup.rate < inner {
            let (clock, delay) = GraphClock::new(setup.rate, delay);
            (Some(Box::new(clock)), delay)
        } else {
            (None, delay)
        };
        let dry = setup
            .dry
            .filter(|_| K::DRY.is_none())
            .map(|(index, value)| Dry::new(index, value, delay));
        (
            Box::new(Self {
                kernel: K::prepare(inner, setup.seed),
                clock,
                dry,
            }),
            delay,
        )
    }
}

// A dry decision travels with its input, not the callback returning it.
// Keep the kernel running in all cases so unmuting retains real tails.
struct Dry {
    index: usize,
    value: f32,
    history: Box<[[Option<f64>; 2]]>,
    next: usize,
    filled: bool,
    initial: [Option<f64>; 2],
}

impl Dry {
    fn new(index: usize, value: f32, delay: u32) -> Self {
        Self {
            index,
            value,
            history: vec![[None; 2]; delay as usize].into_boxed_slice(),
            next: 0,
            filled: false,
            initial: [None; 2],
        }
    }

    fn reset(&mut self) {
        self.next = 0;
        self.filled = false;
    }

    fn apply(&mut self, input: [f64; 2], wet: [f64; 2], controls: &[[f32; 2]]) -> [f64; 2] {
        let mut frame =
            std::array::from_fn(|ch| (controls[self.index][ch] == self.value).then_some(input[ch]));
        if !self.history.is_empty() {
            // Extend the first setting back through the analysis window.
            // A wet start retains its pre-ringing. A dry start is silent.
            if !self.filled && self.next == 0 {
                self.initial = frame.map(|sample| sample.map(|_| 0.));
            }
            std::mem::swap(&mut frame, &mut self.history[self.next]);
            if !self.filled {
                frame = self.initial;
            }
            self.next += 1;
            if self.next == self.history.len() {
                self.next = 0;
                self.filled = true;
            }
        }
        std::array::from_fn(|ch| frame[ch].unwrap_or(wet[ch]))
    }
}

impl<K: CleanKernel<N>, const N: usize> Render for Frames<K, N> {
    fn reset(&mut self) {
        self.kernel.reset();
        if let Some(clock) = &mut self.clock {
            clock.reset();
        }
        if let Some(dry) = &mut self.dry {
            dry.reset();
        }
    }

    fn process(&mut self, controls: Controls<'_>, left: &mut [f64], right: &mut [f64]) {
        let params = std::array::from_fn(|i| match controls {
            Controls::Shared(p) => [p[i].clamp(0., 1.); 2],
            Controls::Independent(p) => p[i].map(|x| x.clamp(0., 1.)),
        });
        for (l, r) in left.iter_mut().zip(right) {
            // Bound the wet path like a plug-in input, retaining signed zero
            // and the full precision of tiny dry samples.
            let input = [*l, *r].map(|x| {
                if x.abs() <= f64::from(f32::MAX) {
                    x
                } else {
                    0.
                }
            });
            let wet = if let Some(clock) = &mut self.clock {
                clock.process(input, params, &mut |x, p| self.kernel.frame(x, p))
            } else {
                self.kernel.frame(input, &params)
            };
            [*l, *r] = match &mut self.dry {
                Some(dry) => dry.apply(input, wet, &params),
                None => wet,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Controls, Error};
    use crate::{Menu, Metadata, Parameter};

    #[test]
    fn independent_lanes_must_share_one_setup_value() {
        const MENU: Menu = Menu::indexed(&["Short", "Long"]);
        const META: Metadata = Metadata::mono(
            "Pair",
            &[
                Parameter::new("Gain", 0.5),
                Parameter::new("Delay", 0.).menu(MENU),
            ],
        )
        .with_setup_latency(1, |x| MENU.index(x) as u32, 0);
        let different = Controls::Independent(&[[0., 1.], [0., 1.]]);
        assert_eq!(
            different.validate(&META, true),
            Err(Error::IndependentUnavailable)
        );
        let same = Controls::Independent(&[[0., 1.], [1., 1.]]);
        assert_eq!(same.validate(&META, true).unwrap().1, Some(1.));
    }
}
