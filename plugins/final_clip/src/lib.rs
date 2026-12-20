//! FinalClip · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    clip::{Curve, Lookahead, Timed, working_sample},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

const MAX_SLEW: f64 = 0.618033988749894;
const CURVE: Curve = Curve {
    threshold: 1.618033988749894,
    edge: 1.0,
    sustain: MAX_SLEW,
    hardness: MAX_SLEW,
    softness: 0.381966011250105,
};

type Clipper = Timed<[Lookahead; 2], 2>;

#[derive(Debug, Default)]
struct State {
    clips: Clipper,
}

fn limit_and_clip(channel: &mut Lookahead, sample: f64, precision: Precision) -> f64 {
    let mut input = sample.clamp(-4.0, 4.0);
    let previous = channel.previous();
    if input - previous > MAX_SLEW {
        input = working_sample(previous + MAX_SLEW, precision);
    }
    if input - previous < -MAX_SLEW {
        input = working_sample(previous - MAX_SLEW, precision);
    }
    channel.soft_clip(input, CURVE, precision)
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
                    limit_and_clip(a, *l, precision),
                    limit_and_clip(b, *r, precision),
                ]
            });
        }
    }
}
