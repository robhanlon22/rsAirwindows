//! Silhouette · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, listening::Silhouette, math, noise};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect =
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Calibrated<State, 1>, 1, 0b1>;

#[derive(Debug, Default)]
struct State {
    left: Silhouette,
    right: Silhouette,
    noise: noise::Stereo,
}

impl airwindows_dsp::resample::Direct<1> for State {
    fn direct(input: [f64; 2], params: &[f32; 1]) -> [f64; 2] {
        input.map(|x| x * (1. - f64::from(params[0]).powf(5.)))
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let wet = f64::from(params[0]).powf(5.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = [
                self.left.process(dry[0], &mut self.noise.left),
                self.right.process(dry[1], &mut self.noise.right),
            ];
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}
