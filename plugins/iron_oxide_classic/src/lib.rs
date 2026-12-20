//! IronOxideClassic · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, tape};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    oxide: tape::Oxide,
    controls: airwindows_dsp::ramp::Gains<3>,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[drive, speed, trim] = params;
        let input_gain = 10_f64.powf((f64::from(drive) * 36.0 - 18.0) / 20.0);
        let output_gain = 10_f64.powf((f64::from(trim) * 36.0 - 18.0) / 20.0);
        let scale = math::scale(rate);
        let ips = tape::inches_per_second(speed);
        for (l, r) in left.iter_mut().zip(right) {
            let [input_gain, output_gain, ips] =
                self.controls.follow([input_gain, output_gain, ips], rate);
            let response = tape::OxideResponse::new(ips, ips, scale);
            let input = self.noise.input(*l, *r);
            let output = self
                .oxide
                .process(input, input_gain, &response)
                .map(|x| x * output_gain);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
