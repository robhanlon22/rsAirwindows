//! Fixed-frequency high and low cuts and their resonance tables.
pub use super::direct::Direct;
use super::{Coefficients, Highpass, Lowpass, Section};
use crate::{Precision, noise};

#[expect(
    clippy::approx_constant,
    reason = "Use the original rounded Butterworth resonances"
)]
pub const THREE: [f64; 3] = [1.93185165, 0.70710678, 0.51763809];
#[expect(
    clippy::approx_constant,
    reason = "Use the original rounded Butterworth resonances"
)]
pub const FIVE: [f64; 5] = [0.50623256, 0.56116312, 0.70710678, 1.10134463, 3.19622661];
#[expect(
    clippy::approx_constant,
    reason = "Use the original rounded Butterworth resonances"
)]
pub const SEVEN: [f64; 7] = [
    4.46570214, 1.51387132, 0.93979296, 0.70710678, 0.59051105, 0.52972649, 0.50316379,
];

#[derive(Debug)]
pub struct Cut<const N: usize, const HIGH_PASS: bool = false> {
    stages: [Direct; N],
    noise: noise::Stereo,
}

impl<const N: usize, const HIGH_PASS: bool> Cut<N, HIGH_PASS> {
    pub fn process(
        &mut self,
        precision: Precision,
        rate: f64,
        frequencies: [f64; N],
        resonances: [f64; N],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let coefficients: [_; N] = std::array::from_fn(|i| {
            let freq = frequencies[i] / rate;
            let q = resonances[i];
            if HIGH_PASS {
                Coefficients::tune::<Highpass>(freq, q)
            } else {
                Coefficients::tune::<Lowpass>(freq, q)
            }
        });
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.input(*l, *r);
            for (stage, &coeff) in self.stages.iter_mut().zip(&coefficients) {
                frame = stage.filter(frame, coeff);
            }
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[derive(Debug)]
pub struct LowpassBank<const N: usize> {
    stages: [Section; N],
    noise: noise::Stereo,
}

impl<const N: usize> LowpassBank<N> {
    pub fn process(
        &mut self,
        precision: Precision,
        frequency: f64,
        q: [f64; N],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let coefficients = q.map(|resonance| Coefficients::tune::<Lowpass>(frequency, resonance));
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.input(*l, *r);
            for (stage, &coeff) in self.stages.iter_mut().zip(&coefficients) {
                frame = stage.filter(frame, coeff);
            }
            // The 25 kHz designs keep their seeds fixed on the double path.
            [*l, *r] = if precision.is_single() {
                self.noise.output(frame, precision)
            } else {
                frame
            };
        }
    }
}

impl<const N: usize, const HIGH_PASS: bool> Default for Cut<N, HIGH_PASS> {
    fn default() -> Self {
        Self {
            stages: std::array::from_fn(|_| Direct::default()),
            noise: noise::Stereo::default(),
        }
    }
}
impl<const N: usize> Default for LowpassBank<N> {
    fn default() -> Self {
        Self {
            stages: std::array::from_fn(|_| Section::default()),
            noise: noise::Stereo::default(),
        }
    }
}
