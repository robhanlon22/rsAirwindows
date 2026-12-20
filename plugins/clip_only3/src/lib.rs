//! ClipOnly3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    clip::{Lookahead, SlewLimits, Timed},
    noise,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

type Clipper = Timed<[Lookahead; 2], 2>;

#[derive(Debug, Default)]
struct State {
    clips: Clipper,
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
        self.clips.prepare(sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            [*l, *r] = self.clips.process_frame(|[a, b]| {
                [
                    a.slew_clip(*l, self.noise.left, SlewLimits::clip_only3(1)),
                    b.slew_clip(*r, self.noise.right, SlewLimits::clip_only3(1)),
                ]
            });
            self.noise.advance();
        }
    }
}
