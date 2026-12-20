//! ClipOnly · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    clip::{Curve, Lookahead, Timed},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

// ClipOnly uses the full coefficient precision. ClipOnly2 rounds these products.
const THRESHOLD: f64 = 0.9549925859;
const HARDNESS: f64 = 0.7390851332151606;
const CURVE: Curve = Curve {
    threshold: THRESHOLD,
    edge: THRESHOLD * HARDNESS,
    sustain: THRESHOLD * (1.0 - HARDNESS),
    hardness: HARDNESS,
    softness: 1.0 - HARDNESS,
};

type Clipper = Timed<[Lookahead; 2], 2>;

#[derive(Debug, Default)]
struct State {
    clips: Clipper,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.clips.prepare(sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            [*l, *r] = self.clips.process_frame(|[a, b]| {
                [
                    a.soft_clip(l.clamp(-4.0, 4.0), CURVE, precision),
                    b.soft_clip(r.clamp(-4.0, 4.0), CURVE, precision),
                ]
            });
        }
    }
}
