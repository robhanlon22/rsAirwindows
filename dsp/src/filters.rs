//! Shared filter responses, coefficient ramps and signal paths for the
//! X, Y, Z, Region, crossover and tone control families.
use crate::{biquad::Stereo, ramp::Ramp};

pub(crate) mod baxandall;
pub(crate) mod classic;
pub(crate) mod crossover;
pub(crate) mod drive;
pub(crate) mod kalman;
pub(crate) mod limits;
pub(crate) mod regions;
pub(crate) mod sections;
pub(crate) mod y;
pub(crate) mod z;

#[expect(
    clippy::approx_constant,
    reason = "Preserve the rounded Q used by the original X and Region bands"
)]
const REGION_Q: f64 = 0.7071;

pub(crate) trait Response: Default + Send {
    const Y_RESONANCE_FLOOR: f64 = 0.5571;

    fn numerator(k: f64, norm: f64, resonance: f64) -> [f64; 3];
}

#[derive(Default)]
pub(crate) struct Lowpass;
#[derive(Default)]
pub(crate) struct Highpass;
#[derive(Default)]
pub(crate) struct Bandpass;
#[derive(Default)]
pub(crate) struct Notch;

impl Response for Lowpass {
    fn numerator(k: f64, norm: f64, _: f64) -> [f64; 3] {
        let gain = k * k * norm;
        [gain, 2.0 * gain, gain]
    }
}

impl Response for Highpass {
    fn numerator(_: f64, norm: f64, _: f64) -> [f64; 3] {
        [norm, -2.0 * norm, norm]
    }
}

impl Response for Bandpass {
    fn numerator(k: f64, norm: f64, resonance: f64) -> [f64; 3] {
        let gain = k / resonance * norm;
        [gain, 0.0, -gain]
    }
}

impl Response for Notch {
    const Y_RESONANCE_FLOOR: f64 = 0.0001;

    fn numerator(k: f64, norm: f64, _: f64) -> [f64; 3] {
        let gain = (1.0 + k * k) * norm;
        [gain, 2.0 * (k * k - 1.0) * norm, gain]
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct Coefficients {
    feedforward: [f64; 3],
    feedback: [f64; 2],
}

impl Coefficients {
    fn tune<R: Response>(frequency: f64, resonance: f64) -> Self {
        let k = (std::f64::consts::PI * frequency).tan();
        let norm = 1.0 / (1.0 + k / resonance + k * k);
        Self {
            feedforward: R::numerator(k, norm, resonance),
            feedback: [
                2.0 * (k * k - 1.0) * norm,
                (1.0 - k / resonance + k * k) * norm,
            ],
        }
    }

    fn interpolate(self, target: Self, ramp: Ramp) -> Self {
        Self {
            feedforward: std::array::from_fn(|i| {
                ramp.between(self.feedforward[i], target.feedforward[i])
            }),
            feedback: std::array::from_fn(|i| ramp.between(self.feedback[i], target.feedback[i])),
        }
    }
}

#[derive(Debug, Default)]
struct Section {
    history: [[f64; 2]; 2],
}

impl Section {
    // On Z2 the clipped output must feed back into both integrators.
    fn filter<const CLIP: bool>(
        &mut self,
        input: [f64; 2],
        coefficients: Coefficients,
    ) -> [f64; 2] {
        let [a0, a1, a2] = coefficients.feedforward;
        let [b1, b2] = coefficients.feedback;
        std::array::from_fn(|i| {
            let [first, second] = &mut self.history[i];
            let output = input[i] * a0 + *first;
            let output = if CLIP {
                output.clamp(-1.0, 1.0)
            } else {
                output
            };
            *first = input[i] * a1 - output * b1 + *second;
            *second = input[i] * a2 - output * b2;
            output
        })
    }
}

fn tune_pair(pair: &mut [Stereo; 2], frequency: f64, resonance: f64) {
    for filter in pair {
        filter.freq = frequency;
        filter.reso = resonance;
        filter.tune_lowpass();
    }
}

fn lowpass(filter: &mut Stereo, [l, r]: [f64; 2]) -> [f64; 2] {
    [filter.left(l), filter.right(r)]
}
