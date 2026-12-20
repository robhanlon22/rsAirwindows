//! Mono and stereo editions share controls and an envelope per frame.
//! Mono descriptors run two independent one-channel instances via Dual.
use crate::{Kernel, MonoKernel, Precision, math::peak, noise};

mod align;
pub use align::Aligned;
pub mod butter;
pub mod classic;
pub mod curve;
pub mod dub;
pub mod dynamics;
pub mod orbit_kick;
pub mod podcast;
pub mod pop;
pub mod pressure;
pub mod pyewacket;
pub mod soft_gate;
pub mod squish;
pub mod surge;

/// Repeated updates over one legacy frame retain exactly the same
/// fraction of the old envelope. Preserve the original coefficient
/// bit for bit at the reference rate, including very small values.
#[inline]
pub fn pole_rate(amount: f64, scale: f64) -> f64 {
    if scale == 1. || amount == 1. {
        amount
    } else {
        -((-amount).ln_1p() / scale).exp_m1()
    }
}

/// Reuse an exact calibrated coefficient while unrelated controls move.
/// The cache key includes the host scale so a rate change takes effect
/// on the first new frame.
#[derive(Debug, Default, Clone, Copy)]
struct Pole {
    amount: f64,
    scale: f64,
    value: f64,
}

impl Pole {
    #[inline]
    fn at(&mut self, amount: f64, scale: f64) -> f64 {
        if self.amount != amount || self.scale != scale {
            self.amount = amount;
            self.scale = scale;
            self.value = pole_rate(amount, scale);
        }
        self.value
    }
}

/// A detector tap can look back up to 106 frames at 192 kHz.
/// Keep sidechain automation aligned to the frame being analysed.
/// The direct signal, makeup and wet mix stay on the host timeline.
#[derive(Debug)]
pub struct Sidechain<const N: usize> {
    clock: crate::resample::Detector,
    settings: [[f64; N]; 128],
    write: usize,
}
impl<const N: usize> Default for Sidechain<N> {
    fn default() -> Self {
        Self {
            clock: Default::default(),
            settings: [[0.; N]; 128],
            write: 0,
        }
    }
}
impl<const N: usize> Sidechain<N> {
    pub fn prepared(c: crate::Preparation) -> Self {
        Self {
            clock: crate::resample::Detector::prepared(c),
            settings: [[0.; N]; 128],
            write: 0,
        }
    }
    /// Clear signal and control histories without acquiring another converter.
    pub fn reset(&mut self) {
        self.clock.reset();
        self.settings.fill([0.; N]);
        self.write = 0;
    }

    #[inline]
    pub fn input(
        &mut self,
        dry: [f64; 2],
        rate: f64,
        settings: [f64; N],
    ) -> Option<([f64; 2], [f64; N])> {
        let now = self.write;
        self.settings[now] = settings;
        self.write = (now + 1) & 127;
        let input = self.clock.input(dry, rate)?;
        let age = self.clock.control_delay();
        Some((input, self.settings[now.wrapping_sub(age) & 127]))
    }
    #[inline]
    pub fn interpolate(&self, values: [f64; 2]) -> f64 {
        self.clock.interpolate(values)
    }
}

pub trait Dynamics<const P: usize>: Default + Send {
    fn prepared(_c: crate::Preparation) -> Self {
        Self::default()
    }
    type Settings;
    const DECORRELATE: bool = false;
    const HIGH_GAIN: bool = false;
    /// Override when a detector owns storage or shared coefficient tables.
    fn reset(&mut self) {
        *self = Self::default();
    }

    /// Track the input before replacing near-zero samples with noise.
    fn observe_input<const N: usize>(&mut self, _raw: [f64; N]) {}
    fn prepare<const N: usize>(&mut self, rate: f64, params: &[f32; P]) -> Self::Settings;
    fn process<const N: usize>(&mut self, dry: [f64; N], settings: &Self::Settings) -> [f64; N];
}

// A few mono plug-ins store the transformed control as a float.
fn control<const N: usize>(value: f64) -> f64 {
    if N == 1 {
        f64::from(value as f32)
    } else {
        value
    }
}

#[derive(Debug, Default)]
pub struct Stereo<T> {
    processor: T,
    noise: noise::Stereo,
}

impl<T: Dynamics<P>, const P: usize> Kernel<P> for Stereo<T> {
    fn prepared(c: crate::Preparation) -> Self {
        Self {
            processor: T::prepared(c),
            noise: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.processor.reset();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; P],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = self.processor.prepare::<2>(rate, params);
        for (l, r) in left.iter_mut().zip(right) {
            self.processor.observe_input([*l, *r]);
            let dry = if T::HIGH_GAIN {
                self.noise.high_gain_input(*l, *r)
            } else {
                self.noise.input(*l, *r)
            };
            let frame = self.processor.process(dry, &settings);
            [*l, *r] = if T::DECORRELATE {
                self.noise.output_decorrelated(frame, precision)
            } else {
                self.noise.output(frame, precision)
            };
        }
    }
}

#[derive(Debug)]
pub struct Mono<T> {
    processor: T,
    seed: u32,
}
const MONO_SEED: u32 = 123_456_789;

impl<T: Default> Default for Mono<T> {
    fn default() -> Self {
        Self {
            processor: T::default(),
            seed: MONO_SEED,
        }
    }
}
impl<T: Dynamics<P>, const P: usize> MonoKernel<P> for Mono<T> {
    fn prepared(c: crate::Preparation) -> Self {
        Self {
            processor: T::prepared(c),
            seed: MONO_SEED,
        }
    }
    fn reset(&mut self) {
        self.processor.reset();
        self.seed = MONO_SEED;
    }

    fn render_mono(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; P],
        samples: &mut [f64],
    ) {
        let settings = self.processor.prepare::<1>(rate, params);
        for sample in samples {
            self.processor.observe_input([*sample]);
            let input = if T::HIGH_GAIN {
                noise::high_gain_denormal(*sample, self.seed)
            } else {
                noise::denormal(*sample, self.seed)
            };
            let [mut output] = self.processor.process([input], &settings);
            // The original mono editions dither on both host paths.
            noise::xorshift(&mut self.seed);
            noise::dither(
                &mut output,
                self.seed,
                if T::DECORRELATE { 3.553e-44 } else { 5.5e-36 },
            );
            *sample = output;
        }
    }
}
