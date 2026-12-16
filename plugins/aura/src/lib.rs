//! Aura · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

use airwindows_dsp::vinyl::{MovingAverage, window};

#[derive(Debug, Default)]
struct Channel {
    last: f64,
    velocity: f64,
    corrections: MovingAverage<20>,
}

impl Channel {
    fn process(&mut self, input: f64, weights: &[f64; 20], damping: f64) -> f64 {
        let correction = self.velocity - (self.last - input);
        let velocity = self.velocity + self.corrections.push(correction, weights);
        self.last += velocity;
        self.velocity = -velocity * damping;
        self.last
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [voicing, wet] = params.map(f64::from);
        let length = voicing * 10.0;
        let extension = wet.powf(3.0) * 0.187859642462067;
        let weights = window((length + extension).max(1.0), length.max(1.0));
        let damping = (voicing * (1.0 - extension)).powf(2.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let frame =
                std::array::from_fn(|ch| self.channels[ch].process(dry[ch], &weights, damping));
            [*l, *r] = self.noise.output(math::mix(dry, frame, wet), precision);
        }
    }
}
