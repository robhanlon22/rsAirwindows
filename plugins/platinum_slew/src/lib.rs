//! PlatinumSlew · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("PlatinumSlew", "rsplsl", &[Parameter::new("Slew", 0.0)]);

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
