//! UnBox · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Precision, console,
    delay::{Fir, Weights},
    math, noise, ramp, vinyl,
};

airwindows_dsp::plugin!(
    stereo,
    ramp::Continuous<ramp::Batched<State>, 3>,
    metadata::METADATA
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    channels: [Channel; 2],
}

#[derive(Default)]
struct Channel {
    pre: [Fir<32, 1>; 2],
    post: Fir<64, 1>,
    bass: [f64; 2],
}

impl Channel {
    fn saturate(&mut self, x: f64, width: f64, weights: &Weights<32>) -> f64 {
        let first = self.pre[0].process([x], weights);
        let [second] = self.pre[1].process(first, weights);
        let driven = (second * width).clamp(-1.2533141373155, 1.2533141373155);
        console::curve::spiral(driven) / width
    }

    fn highpass(&mut self, delta: f64, amount: math::Lowpass, weights: &Weights<64>) -> f64 {
        let [mut filtered] = self.post.process([delta], weights);
        for bass in &mut self.bass {
            filtered -= amount.process(bass, filtered);
        }
        filtered
    }
}

impl ramp::Segments<3> for State {
    fn process<'a>(
        &mut self,
        precision: Precision,
        rate: f64,
        segments: impl ExactSizeIterator<Item = ramp::Segment<'a, 3>>,
    ) {
        let scale = math::scale(rate);
        let first = Weights::fractional_curve(scale, segments.len());
        let last = Weights::fractional_curve(scale, segments.len());
        for (params, left, right) in segments {
            let [drive, amount, trim] = params.map(f64::from);
            let gain = drive * 2.0;
            let trim = trim * 2.0;
            let width = (amount + 1.0) * (amount + 1.0);
            let cutoff = math::Lowpass::new(width * 0.00052, rate);
            let pre = first(vinyl::weights::<5>(width));
            let post = last(vinyl::weights::<10>(width * 2.));
            for (l, r) in left.iter_mut().zip(right) {
                let input = self.noise.input(*l * gain, *r * gain);
                let output = std::array::from_fn(|i| {
                    let channel = &mut self.channels[i];
                    let body = channel.saturate(input[i], width, &pre);
                    let removed = channel.highpass(input[i] - body, cutoff, &post);
                    (input[i] - removed) * trim
                });
                [*l, *r] = self.noise.output(output, precision);
            }
        }
    }
}
