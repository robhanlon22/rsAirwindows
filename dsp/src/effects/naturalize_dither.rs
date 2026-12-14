//! NaturalizeDither · Airwindows (MIT)
use crate::{
    quantize::{self, Benford},
    Descriptor, Kernel,
};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("NaturalizeDither", "rsndth", &[]);

#[derive(Default)]
struct State {
    channels: [Benford; 2],
    noise: crate::noise::Stereo,
}
fn naturalize(channel: &mut Benford, x: f64, seed: u32) -> f64 {
    let mut scaled = x * quantize::HD;
    if scaled > 0.0 {
        scaled += 0.3333333333;
    }
    if scaled < 0.0 {
        scaled -= 0.3333333333;
    }
    scaled += f64::from(seed) / crate::noise::UINT_MAX * 0.6666666666;
    channel.round_legacy(scaled) / quantize::HD
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            *l = naturalize(&mut self.channels[0], a, self.noise.left);
            *r = naturalize(&mut self.channels[1], b, self.noise.right);
            self.noise.advance();
        }
    }
}
