//! ConsoleLABuss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, bass, console::strip::LinearControl, math, noise, ramp, slew,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    noise: noise::Stereo,
    previous: [f64; 2],
    sub: bass::Filter<3>,
    gain: LinearControl,
}

fn decode(sample: f64) -> f64 {
    let x = sample.clamp(-2.8, 2.8);
    x * 2.0 / (3.0 - x.abs())
}

impl State {
    // Unlike MC and MD, LA stores the clamped reference but sends
    // the unrestricted result of the slew limit to the master gain.
    fn limit(&mut self, input: [f64; 2], threshold: f64) -> [f64; 2] {
        std::array::from_fn(|i| {
            let last = self.previous[i];
            let output = slew::limit(input[i], last, input[i] - last, threshold * last.cos());
            self.previous[i] = output.clamp(-1., 1.);
            output
        })
    }
}

impl Kernel<1> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let scale = math::scale(sample_rate);
        self.gain.set(f64::from(params[0].sqrt()));
        let threshold = 0.718 / scale;
        let warp = bass::warp(scale);
        for (l, r, ramp) in span.frames(left, right) {
            let input = self.noise.input(*l, *r);
            let gain = self.gain.at(ramp);
            let input = self.sub.subtract_at(input, 0.0011, warp);
            let decoded = std::array::from_fn(|i| decode(input[i] * gain) * gain);
            let output = self.limit(decoded, threshold).map(|x| x * gain);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
