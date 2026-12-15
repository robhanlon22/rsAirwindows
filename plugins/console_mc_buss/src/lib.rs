//! ConsoleMCBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, console::curve, math, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("ConsoleMCBuss", "rscmcb", &[Parameter::new("Master", 1.0)]);

#[derive(Debug, Default)]
struct Channel {
    sub: [f64; 4],
    previous: f64,
}

impl Channel {
    fn remove_sub(&mut self, input: f64, trim: f64) -> f64 {
        let mut bass = input * trim;
        for stage in &mut self.sub {
            bass = math::bass_stage(stage, bass);
        }
        input - bass.clamp(-0.25, 0.25) * 16.0
    }

    fn limit(&mut self, input: f64, threshold: f64) -> f64 {
        // Measure the change against the full previous output before
        // clamping the reference used for this sample's cosine limit.
        let difference = input - self.previous;
        let reference = self.previous.clamp(-1.0, 1.0);
        let limit = threshold * reference.cos();
        self.previous = if difference > limit {
            reference + limit
        } else if -difference > limit {
            reference - limit
        } else {
            input
        };
        self.previous
    }
}

#[derive(Debug)]
struct State {
    channels: [Channel; 2],
    master: f64,
    noise: noise::Stereo,
}
impl Default for State {
    fn default() -> Self {
        Self {
            channels: Default::default(),
            master: 1.0,
            noise: Default::default(),
        }
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(sample_rate);
        let previous = std::mem::replace(&mut self.master, f64::from(params[0].sqrt()));
        let threshold = 0.5171104 / scale;
        let sub_trim = 0.001 / scale;
        for (l, r, ramp) in ramp::frames(left, right) {
            let input = self.noise.input(*l, *r);
            let gain = ramp.between(previous, self.master);
            let output = std::array::from_fn(|i| {
                let body = self.channels[i].remove_sub(input[i], sub_trim);
                let decoded = curve::seven_buss(body * gain);
                self.channels[i].limit(decoded * gain, threshold) * gain
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
