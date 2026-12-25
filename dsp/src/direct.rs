//! Checked processing at a fixed graph rate. Use `airwindows-processors` to link kernels.
//!
//! Each instance owns its history. Prepare and drop it off the audio thread.
//! Shared controls follow the descriptor's parameter order and normalized ranges.

use crate::{Descriptor, Effect, processor::clock_rate};
use std::{fmt, ops::RangeInclusive};

/// Processing policy chosen once at preparation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Mode {
    /// The plug-in's double path, including its ramps, noise and block semantics.
    Plugin,
    /// Exact frame controls with no denormal excitation or output dither.
    Clean,
    /// Clean processing with a repeatable, instance-local modulation seed.
    Seeded(u32),
}

/// One normalized setting per parameter, held for the duration of this call.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Controls<'a> {
    /// Both channels use the same settings.
    Shared(&'a [f32]),
    /// Each parameter has a left and right setting. Setup menus must agree.
    Independent(&'a [[f32; 2]]),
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
    min_rate: f64,
    seeded: bool,
    independent: bool,
    prepare: fn(f64, Option<u32>) -> Box<dyn Render>,
}

impl Entry {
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
            min_rate: K::MIN_RATE,
            seeded: K::SEEDED,
            independent: K::INDEPENDENT,
            prepare: |rate, seed| Box::new(Frames::<K, N>(K::prepare(rate, seed))),
        });
        self
    }

    /// Shared metadata, latency rules and original plug-in constructors.
    pub fn descriptor(&self) -> &'static Descriptor {
        self.descriptor
    }

    /// Whether this mode accepts [Controls::Independent].
    #[must_use]
    pub fn supports_independent(&self, mode: Mode) -> bool {
        mode != Mode::Plugin
            && self.clean.as_ref().is_some_and(|clean| clean.independent)
            && self.rates(mode).is_ok()
    }

    /// Supported sample rates in Hz, including fractional rates.
    ///
    /// # Errors
    /// Returns an error if the requested processing policy is unavailable.
    pub fn rates(&self, mode: Mode) -> Result<RangeInclusive<f64>, Error> {
        let minimum = match mode {
            Mode::Plugin => 44_100.,
            Mode::Clean => self.clean.as_ref().ok_or(Error::CleanUnavailable)?.min_rate,
            Mode::Seeded(_) => {
                self.clean
                    .as_ref()
                    .filter(|c| c.seeded)
                    .ok_or(Error::SeedUnavailable)?
                    .min_rate
            }
        };
        Ok(minimum..=192_000.)
    }

    /// Allocate a processor for one rate in Hz. Recreate it for a rate change.
    ///
    /// # Errors
    /// Rejects unavailable modes and rates outside [Self::rates].
    pub fn prepare(&self, rate: f64, mode: Mode) -> Result<Processor, Error> {
        if !self.rates(mode)?.contains(&rate) {
            return Err(Error::UnsupportedRate);
        }
        let rate = clock_rate(rate);
        let backend = match mode {
            Mode::Plugin => Backend::Plugin((self.descriptor.activate)(rate)),
            Mode::Clean | Mode::Seeded(_) => {
                let seed = if let Mode::Seeded(value) = mode {
                    Some(value)
                } else {
                    None
                };
                let clean = self.clean.as_ref().ok_or(Error::CleanUnavailable)?;
                Backend::Clean((clean.prepare)(rate, seed))
            }
        };
        Ok(Processor {
            descriptor: self.descriptor,
            rate,
            independent: self.supports_independent(mode),
            latency: self.descriptor.latency_at(rate),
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
    Clean(Box<dyn Render>),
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
            Backend::Clean(clean) => clean.reset(),
        }
        self.latency = self.descriptor.latency_at(self.rate);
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
        let expected = self.descriptor.params.len();
        let (actual, values) = match controls {
            Controls::Shared(p) => (p.len(), p),
            Controls::Independent(_) if !self.independent => {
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
        if left.is_empty() {
            return Ok(());
        }
        if let Some(index) = self.descriptor.setup_parameter() {
            // Both channels must agree on a single setup delay.
            let value = match controls {
                Controls::Shared(p) => p[index],
                Controls::Independent(p) if p[index][0] == p[index][1] => p[index][0],
                Controls::Independent(_) => return Err(Error::IndependentUnavailable),
            };
            self.latency = self.descriptor.configured_latency(self.rate, |_| value);
        }
        match &mut self.backend {
            Backend::Plugin(plugin) => plugin.process(self.rate, values, left, right),
            Backend::Clean(clean) => clean.process(controls, left, right),
        }
        Ok(())
    }
}

/// Kernel-side extension for independent, noise-free frame updates.
/// Implementations share their signal stages with the plug-in, retain all
/// storage across reset, and report the same latency as their descriptor.
pub trait CleanKernel<const N: usize>: Send + 'static {
    /// Lowest supported graph rate in Hz.
    const MIN_RATE: f64 = 44_100.;
    /// Whether callers can seed modulation.
    const SEEDED: bool = false;
    /// Whether each channel can take its own settings.
    const INDEPENDENT: bool = false;

    /// Allocate state at the checked graph rate.
    fn prepare(rate: f64, seed: Option<u32>) -> Self;
    /// Restore prepared state in place.
    fn reset(&mut self);
    /// Advance one graph frame using checked and normalized controls.
    fn frame(&mut self, input: [f64; 2], controls: &[[f32; 2]; N]) -> [f64; 2];
}

trait Render: Send {
    fn reset(&mut self);
    fn process(&mut self, controls: Controls<'_>, left: &mut [f64], right: &mut [f64]);
}

struct Frames<K, const N: usize>(K);

impl<K: CleanKernel<N>, const N: usize> Render for Frames<K, N> {
    fn reset(&mut self) {
        self.0.reset();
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
            [*l, *r] = self.0.frame(input, &params);
        }
    }
}
