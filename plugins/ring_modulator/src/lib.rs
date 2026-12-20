//! RingModulator · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise, ramp,
    ring::{Carrier, Mix},
};

airwindows_dsp::plugin!(stereo, ramp::Continuous<State, 4>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    carriers: [Carrier; 2],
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
        let increment = [left_freq, right_freq].map(|freq| freq.powf(5.));
        let mix = Mix::new(soar, mix);
        for (l, r) in left.iter_mut().zip(right) {
            let input = [*l, *r];
            let output = std::array::from_fn(|i| {
                self.carriers[i].process(input[i], increment[i] / scale, mix)
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
