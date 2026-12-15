//! ClipOnly3 · Airwindows (MIT)
use crate::{
    Descriptor, Kernel, Precision,
    clip::{Lookahead, SlewLimits},
    noise,
};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("ClipOnly3", "rsclo3", &[]).with_latency(1);

#[derive(Debug, Default)]
struct State {
    left: Lookahead,
    right: Lookahead,
    noise: noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let limits = SlewLimits::clip_only3((crate::math::scale(sample_rate) as u32).clamp(1, 16));
        for (l, r) in left.iter_mut().zip(right) {
            *l = self.left.slew_clip(*l, self.noise.left, limits);
            *r = self.right.slew_clip(*r, self.noise.right, limits);
            noise::xorshift(&mut self.noise.left);
            noise::xorshift(&mut self.noise.right);
        }
    }
}
