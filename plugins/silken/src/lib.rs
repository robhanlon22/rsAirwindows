//! Silken · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, sinc::Moving};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    filter: Moving<true>,
    noise: noise::Stereo,
    previous: [f64; 2],
}

fn soften(previous: &mut f64, input: f64) -> f64 {
    let speed = 1.0 / input.abs().max(1.0);
    let next = input.sin() * 0.9549925859 * speed + *previous * (1.0 - speed);
    // The original descending copy carries the newest value all the way
    // to slot zero each sample. Only the preceding frame is audible.
    std::mem::replace(previous, next)
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.filter.reset();
        self.noise = noise::Stereo::default();
        self.previous = [0.0; 2];
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[silken, control, window] = params;
        let wet = f64::from(silken);
        let scale = math::scale(sample_rate);
        let length = (f64::from(window * window) * 256.0 * scale + 2.0) as usize;
        self.filter.tune_silken(length, control, sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let (sum, aligned) = self.filter.process([*l, *r]);
            let frame = std::array::from_fn(|i| {
                aligned[i] * (wet + 1.0) - soften(&mut self.previous[i], sum[i]) * wet
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
