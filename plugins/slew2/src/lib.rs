//! Slew2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, antialias, noise, slew};

// Only the two-phase antialias residual feeds the conversion filter.
impl airwindows_dsp::resample::Direct<1> for State {
    fn direct(input: [f64; 2], _p: &[f32; 1]) -> [f64; 2] {
        input
    }
}
type Clocked = airwindows_dsp::resample::Calibrated<State, 1>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Clocked, 1>, metadata::METADATA);

#[derive(Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

#[derive(Default)]
struct Channel {
    residual: antialias::Residual,
    previous: f64,
}

impl Channel {
    fn process(&mut self, input: f64, threshold: f64) -> f64 {
        // The reference compares the midpoint with its own dry copy.
        // It advances the antialias filter with zero error, then limits
        // only the second half of the step.
        let midpoint = self.residual.midpoint(input);
        let limited = slew::limit(input, midpoint, input - midpoint, threshold);
        let [half, full] = self.residual.full_step(limited - input);
        let output = input + (full + half + self.previous) / 0.734;
        self.previous = full / 2.0;
        output
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let threshold = slew::threshold(params[0], (2.0 / 44100.0) * rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| self.channels[i].process(input[i], threshold));
            [*l, *r] = frame;
        }
    }
}
