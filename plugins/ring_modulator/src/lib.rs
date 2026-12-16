//! RingModulator · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise, ramp,
    ring::{Carrier, Mix},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    carriers: [Carrier; 2],
    increments: ramp::Targets<2>,
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [left_freq, right_freq, soar, mix] = params.map(f64::from);
        let scale = math::scale(rate);
        let increments = self
            .increments
            .update([left_freq, right_freq].map(|freq| freq.powf(5.) / scale));
        let mix = Mix::new(soar, mix);
        for (l, r, step) in ramp::frames(left, right) {
            let input = [*l, *r];
            let increment = increments.at_or_hold(step);
            let output =
                std::array::from_fn(|i| self.carriers[i].process(input[i], increment[i], mix));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
