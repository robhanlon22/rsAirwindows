//! Elliptical · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise, routing};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State,2>, metadata::METADATA);

use airwindows_dsp::variable_highpass::{Highpass, Settings};

#[derive(Default)]
struct State {
    side: Highpass,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(rate, *params);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let [mid, side] = routing::sum_difference(input);
            let frame = routing::decode(mid, self.side.process(side, &settings));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
