//! Air3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, air, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    channels: [air::Timed; 2],
    timing: air::Timing,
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
        let gains = air::Gains::new(params[0], params[1], 1.);
        self.timing.prepare(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output =
                std::array::from_fn(|i| self.channels[i].process(input[i], &gains, &self.timing));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
