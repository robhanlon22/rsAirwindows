//! DeRez4 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DeRez4",
    "rsdrz4",
    &[
        Parameter::new("DownRez", 0.618),
        Parameter::new("Bright", 0.618),
        Parameter::new("Bassis", 0.382),
        Parameter::new("Output", 1.0),
    ],
);

use crate::de_rez::{Clock, Interpolator, Tone};
#[derive(Default)]
struct State {
    channels: [Interpolator; 2],
    noise: crate::noise::Stereo,
}
impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_down_rez,
            control_bright,
            control_bassis,
            control_output,
        ] = params;
        let overallscale = crate::math::scale(sample_rate);
        let tone = Tone::new(control_bright, control_bassis, overallscale);
        let output = f64::from(control_output);
        let clock = Clock::new(f64::from(control_down_rez).powf(2.0 + overallscale));
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = std::array::from_fn(|i| {
                self.channels[i].process(dry[i], &tone, |points, x| {
                    points.advance(x, clock.step);
                    if clock.step > 0.0 {
                        points.interpolate(clock.trim) / clock.trim
                    } else {
                        0.0
                    }
                }) * output
            });
            [*l, *r] = self.noise.output_decorrelated(processed, precision);
        }
    }
}
