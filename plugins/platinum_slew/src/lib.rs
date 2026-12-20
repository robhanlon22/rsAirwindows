//! PlatinumSlew · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

// All ten predictors feed the next pair of asymmetric limits.
type Clocked = airwindows_dsp::resample::Serial<State, 1, 44100>;
airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Clocked, 1>, metadata::METADATA);

use airwindows_dsp::slew;

#[derive(Default)]
struct State {
    stages: [slew::Stage; 10],
    noise: noise::Stereo,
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
        let limits = slew::thresholds(params[0], rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let mut frame = input;
            for (stage, threshold) in self.stages.iter_mut().zip(limits) {
                frame = stage.predict(frame, threshold, &slew::Curve::Platinum);
            }
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
