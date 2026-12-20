//! Slew3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

// The weighted prediction feeds its clipped result back into the three-tap history.
type Clocked = airwindows_dsp::resample::Serial<State, 1, 44100>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Clocked, 1>, metadata::METADATA);

use airwindows_dsp::slew;

#[derive(Default)]
struct State {
    history: [[f64; 3]; 2],
    noise: noise::Stereo,
}

fn limit_weighted_slew(history: &mut [f64; 3], input: f64, threshold: f64) -> f64 {
    const OLD: f64 = 0.381966011250105;
    const NEW: f64 = 0.6180339887498949;
    let [a, b, c] = *history;
    let change = (b - c) * OLD - (a - b) * NEW + (input - a);
    let output = slew::limit(input, a, change, threshold);
    *history = [input * OLD + output * NEW, a, b];
    output
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let threshold = slew::threshold(params[0], math::scale(rate));
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                limit_weighted_slew(&mut self.history[i], input[i], threshold)
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
