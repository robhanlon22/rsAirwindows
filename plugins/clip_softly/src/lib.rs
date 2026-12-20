//! ClipSoftly · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

type Clipper = clip::Timed<[f64; 2], 2>;

#[derive(Debug, Default)]
struct State {
    previous: Clipper,
    noise: noise::Stereo,
}

fn soften_peak(input: f64, previous: &mut f64) -> f64 {
    let speed = 1.0 / input.abs().max(1.0);
    let clipped = clip::sine(input) * 0.9549925859;
    let next = clipped * speed + *previous * (1.0 - speed);
    std::mem::replace(previous, next)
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
        self.previous.prepare(sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let [left, right] = self.noise.input(*l, *r);
            let frame = self
                .previous
                .process_frame(|[a, b]| [soften_peak(left, a), soften_peak(right, b)]);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
