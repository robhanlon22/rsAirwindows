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
    /// Update one edit within a run at a fixed rate. An effect can keep
    /// coefficients for controls that stayed constant over the run.
    fn edit<const N: usize>(
        &mut self,
        rate: f64,
        _previous: &[f32; P],
        params: &[f32; P],
        settings: &mut Self::Settings,
    ) {
        *settings = self.prepare::<N>(rate, params);
    }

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

impl<T> Stereo<T> {
    #[inline(always)]
    fn frame<const P: usize>(
        &mut self,
        precision: Precision,
        l: &mut f64,
        r: &mut f64,
        settings: &<T as Dynamics<P>>::Settings,
    ) where
        T: Dynamics<P>,
    {
        self.processor.observe_input([*l, *r]);
        let dry = if T::HIGH_GAIN {
            self.noise.high_gain_input(*l, *r)
        } else {
            self.noise.input(*l, *r)
        };
        let frame = self.processor.process(dry, settings);
        [*l, *r] = if T::DECORRELATE {
            self.noise.output_decorrelated(frame, precision)
        } else {
            self.noise.output(frame, precision)
        };
    }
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

    fn accepts_curve(_rate: f64) -> bool {
        true
    }
    #[inline(never)]
    fn render_curve(
        &mut self,
        precision: Precision,
        rate: f64,
        curve: &[[f32; P]],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let mut settings = self.processor.prepare::<2>(rate, &curve[0]);
        for (i, (l, r)) in left.iter_mut().zip(right).enumerate() {
            if i > 0 {
                self.processor
                    .edit::<2>(rate, &curve[i - 1], &curve[i], &mut settings);
            }
            self.frame::<P>(precision, l, r, &settings);
        }
    }

    #[inline(always)]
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
            self.frame::<P>(precision, l, r, &settings);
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
impl<T> Mono<T> {
    #[inline(always)]
    fn frame<const P: usize>(&mut self, sample: &mut f64, settings: &<T as Dynamics<P>>::Settings)
    where
        T: Dynamics<P>,
    {
        self.processor.observe_input([*sample]);
        let input = if T::HIGH_GAIN {
            noise::high_gain_denormal(*sample, self.seed)
        } else {
            noise::denormal(*sample, self.seed)
        };
        let [mut output] = self.processor.process([input], settings);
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

    fn accepts_curve(_rate: f64) -> bool {
        true
    }
    #[inline(never)]
    fn render_curve(&mut self, rate: f64, curve: &[[f32; P]], samples: &mut [f64]) {
        let mut settings = self.processor.prepare::<1>(rate, &curve[0]);
        for (i, sample) in samples.iter_mut().enumerate() {
            if i > 0 {
                self.processor
                    .edit::<1>(rate, &curve[i - 1], &curve[i], &mut settings);
            }
            self.frame::<P>(sample, &settings);
        }
    }

    #[inline(always)]
    fn render_mono(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; P],
        samples: &mut [f64],
    ) {
        let settings = self.processor.prepare::<1>(rate, params);
        for sample in samples {
            self.frame::<P>(sample, &settings);
        }
    }
}

#[cfg(test)]
mod automation_tests {
    use super::*;

    #[test]
    fn editing_a_curve_matches_individual_mono_and_stereo_updates() {
        fn compare<T: Dynamics<P>, const P: usize>() {
            let (mut a, mut b) = (Stereo::<T>::default(), Stereo::<T>::default());
            let (mut c, mut d) = (Mono::<T>::default(), Mono::<T>::default());
            let mut params = [0.25; P];
            for rate in [44100., 48000., 47952.048, 96000., 192000.] {
                for precision in [Precision::Single, Precision::Double] {
                    let curve: [[f32; P]; 32] = std::array::from_fn(|i| {
                        let j = (i / 2) % P;
                        params[j] = match i % 5 {
                            0 => -0.,
                            1 => 1.,
                            _ => (i % 11) as f32 / 11.,
                        };
                        params
                    });
                    let mut l: [f64; 32] = std::array::from_fn(|i| {
                        if i % 5 == 0 {
                            0.
                        } else {
                            (i as f64 * 0.37).cos()
                        }
                    });
                    let mut r = l.map(|x| x * 0.3);
                    let mut mono = l;
                    let (mut x, mut y, mut single) = (l, r, mono);
                    a.render_curve(precision, rate, &curve, &mut l, &mut r);
                    c.render_curve(rate, &curve, &mut mono);
                    for (i, point) in curve.iter().enumerate() {
                        b.render(precision, rate, point, &mut x[i..=i], &mut y[i..=i]);
                        d.render_mono(precision, rate, point, &mut single[i..=i]);
                    }
                    assert_eq!(l.map(f64::to_bits), x.map(f64::to_bits));
                    assert_eq!(r.map(f64::to_bits), y.map(f64::to_bits));
                    assert_eq!(mono.map(f64::to_bits), single.map(f64::to_bits));
                }
            }
        }
        compare::<classic::Classic, 4>();
        compare::<dynamics::Dynamics2, 4>();
        compare::<pop::Pop, 8>();
        compare::<pyewacket::Pyewacket, 3>();
        compare::<soft_gate::SoftGate, 3>();
    }
}
