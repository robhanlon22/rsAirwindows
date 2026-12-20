//! SweetWide · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math::Soar, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State,2>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [soar, width] = params.map(f64::from);
        let soar = Soar::new(soar);
        let blend = -(width - 0.5);
        for (l, r) in left.iter_mut().zip(right) {
            let input = [*l, *r].map(noise::flush_tiny);
            let frame = if blend == 0. {
                input
            } else {
                std::array::from_fn(|i| {
                    let matched = soar.match_level(input[i], soar.level(input[1 - i]));
                    matched * blend + input[i] * (1. - blend)
                })
            };
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
