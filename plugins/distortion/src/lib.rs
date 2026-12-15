//! Distortion · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    distortion::{MODES, Shaper},
    math, noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Distortion",
    "rsdstr",
    &[
        Parameter::new("Input", 0.5)
            .curve(|x| (x - 0.5) * 24.0)
            .unit("dB"),
        Parameter::new("Mode", 0.5).menu(MODES),
        Parameter::new("Output", 0.5)
            .curve(|x| (x - 0.5) * 24.0)
            .unit("dB"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct Channel {
    before: [f64; 8],
    after: [f64; 3],
}

fn average(mut sample: f64, stages: &mut [f64]) -> f64 {
    for stage in stages {
        sample = (sample + std::mem::replace(stage, sample)) * 0.5;
    }
    sample
}

impl Channel {
    fn process(&mut self, input: f64, count: usize, shaper: Shaper) -> f64 {
        let smoothed = average(input, &mut self.before[..count]);
        let shaped = shaper.apply(smoothed);
        // The original output cascade starts at stage one, skipping zero.
        let tail = (count / 2).saturating_sub(1);
        average(shaped, &mut self.after[..tail])
    }
}

#[derive(Debug, Default)]
struct State {
    channels: [Channel; 2],
    noise: noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[input, mode, output, wet] = params;
        let gain = |control: f32| 10.0_f64.powf((f64::from(control) - 0.5) * 24.0 / 20.0);
        let input = gain(input);
        let output = gain(output);
        let shaper = Shaper::new(mode, 1.5);
        let count = ((rate / 25000.0) as usize).min(8);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let shaped = std::array::from_fn(|ch| {
                self.channels[ch].process(dry[ch] * input, count, shaper) * output
            });
            [*l, *r] = self
                .noise
                .output(math::mix(dry, shaped, f64::from(wet)), precision);
        }
    }
}
