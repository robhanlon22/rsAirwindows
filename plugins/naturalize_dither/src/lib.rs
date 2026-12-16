//! NaturalizeDither · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, dither,
    quantize::{self, Benford},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    channels: [Benford; 2],
    noise: airwindows_dsp::noise::Stereo,
}
impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: airwindows_dsp::Precision,
        _sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            *l = dither::naturalize(&mut self.channels[0], a * quantize::HD, self.noise.left)
                / quantize::HD;
            *r = dither::naturalize(&mut self.channels[1], b * quantize::HD, self.noise.right)
                / quantize::HD;
            self.noise.advance();
        }
    }
}
