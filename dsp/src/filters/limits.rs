//! Fixed-frequency high and low cuts. Keep direct-form history separate
//! from the transposed sections, especially when the sample rate changes.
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

#[derive(Debug, Default)]
pub struct Direct {
    inputs: [[f64; 2]; 2],
    outputs: [[f64; 2]; 2],
}

impl Direct {
    /// A jump in cutoff can feed the two previous outputs back in phase.
    /// Reduce that pair together, leaving the actual input history intact.
    #[inline]
    pub fn bound<const LIMIT: u16>(&mut self) {
        let [recent, older] = &mut self.outputs;
        for (a, b) in recent.iter_mut().zip(older) {
            crate::biquad::bound_pair::<LIMIT>(a, b);
        }
    }

    #[inline]
    pub fn filter(&mut self, input: [f64; 2], coefficients: Coefficients) -> [f64; 2] {
        self.shaped(input, coefficients, |x| (x, x))
    }

    /// In the original Z filters the clipped output also becomes the next feedback sample.
    #[inline]
    pub(super) fn filter_clipped(
        &mut self,
        input: [f64; 2],
        coefficients: Coefficients,
    ) -> [f64; 2] {
        self.shaped(input, coefficients, |x| {
            let clipped = x.clamp(-1.0, 1.0);
            (clipped, clipped)
        })
    }

    /// A nonlinear section can send different levels to its feedback path
    /// and to the next section. Return (feedback, audible output) in that order.
    #[inline]
    pub(crate) fn shaped(
        &mut self,
        input: [f64; 2],
        coefficients: Coefficients,
        shape: impl Fn(f64) -> (f64, f64),
    ) -> [f64; 2] {
        self.shaped_by_channel(input, coefficients, |_, sample| shape(sample))
    }

    pub(super) fn shaped_by_channel(
        &mut self,
        input: [f64; 2],
        coefficients: Coefficients,
        shape: impl Fn(usize, f64) -> (f64, f64),
    ) -> [f64; 2] {
        let [a0, a1, a2] = coefficients.feedforward;
        let [b1, b2] = coefficients.feedback;
        let output = std::array::from_fn(|ch| {
            let sample = a0 * input[ch] + a1 * self.inputs[0][ch] + a2 * self.inputs[1][ch]
                - b1 * self.outputs[0][ch]
                - b2 * self.outputs[1][ch];
            shape(ch, sample)
        });
        self.inputs = [input, self.inputs[0]];
        self.outputs = [output.map(|pair| pair.0), self.outputs[0]];
        output.map(|pair| pair.1)
    }
}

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

#[cfg(test)]
mod tests {
    use super::Direct;
    #[test]
    fn bounding_outputs_preserves_their_ratio_and_leaves_the_inputs_alone() {
        let inputs = [[1024.0, -320.0], [51.0, -33.0]];
        let mut history = Direct {
            inputs,
            outputs: [[128.0, 2.0], [-32.0, -1.0]],
        };
        history.bound::<64>();
        assert_eq!(history.outputs, [[64.0, 2.0], [-16.0, -1.0]]);
        assert_eq!(history.inputs, inputs);
    }
}
