//! NotJustAnotherCD · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel,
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
        precision: airwindows_dsp::Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for ch in &mut self.channels {
            ch.prepare(rate);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            let dry = |x| airwindows_dsp::clip::working_sample(x, precision);
            *l = self.channels[0].shape_legacy(a, dry(a), quantize::CD);
            *r = self.channels[1].shape_legacy(b, dry(b), quantize::CD);
        }
    }
}
