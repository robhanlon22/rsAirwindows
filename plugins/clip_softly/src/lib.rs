//! ClipSoftly · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Precision, clip, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("ClipSoftly", "rscsof", &[]).with_latency(1);

#[derive(Debug, Default)]
struct State {
    previous_l: f64,
    previous_r: f64,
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
        _sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let [input_l, input_r] = self.noise.input(*l, *r);
            let frame = [
                soften_peak(input_l, &mut self.previous_l),
                soften_peak(input_r, &mut self.previous_r),
            ];
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
