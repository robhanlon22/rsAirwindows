//! Hype · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

use airwindows_dsp::console8::{self, Curvature, Response};

#[derive(Default)]
struct State {
    channels: [Curvature; 2],
    noise: noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let stride = console8::stride(rate);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame =
                std::array::from_fn(|i| self.channels[i].shape(input[i], stride, Response::Hype));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[test]
fn changing_the_sample_rate_cannot_restore_old_audio() {
    airwindows_validation::checks::assert_rate_return::<State, _>([]);
}
