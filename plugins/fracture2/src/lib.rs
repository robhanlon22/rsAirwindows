//! Fracture2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, ramp};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

// Each stage roughly squares the phase. Retain the last representable
// phase if another stage would overflow and make the final sine undefined.
fn phase(mut sample: f64, stages: i32) -> f64 {
    for _ in 0..stages {
        if sample.abs() > f64::MAX.sqrt() {
            break;
        }
        sample *= sample.abs() + 1.0;
    }
    sample
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Controls {
    density: f64,
    threshold: f64,
    output: f64,
    wet: f64,
}

impl Controls {
    fn at(self, target: Self, ramp: ramp::Ramp) -> Self {
        // A rounding error in a constant gain can change the sign of
        // the final sine after eight rounds of phase multiplication.
        Self {
            density: ramp.between_or_hold(self.density, target.density),
            threshold: ramp.between_or_hold(self.threshold, target.threshold),
            output: ramp.between_or_hold(self.output, target.output),
            wet: ramp.between_or_hold(self.wet, target.wet),
        }
    }

    fn apply(self, input: f64, stages: i32) -> f64 {
        let angle = phase(input * self.density, stages);
        let wave = angle.sin();
        let shaped = if angle.abs() > std::f64::consts::FRAC_PI_2 {
            wave * self.threshold + (1.0 - self.threshold).copysign(angle)
        } else {
            wave
        };
        shaped * self.output
    }
}

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    stages: ramp::Crossfade<i32>,
    controls: Option<Controls>,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let [drive, fracture, threshold, output, wet] = params.map(f64::from);
        let stages = (fracture * 8.0) as i32;
        let target = Controls {
            density: drive * 10.0,
            threshold,
            output,
            wet,
        };
        let previous = span.retarget(&mut self.controls, target, Controls::at);
        let constant = previous == target;
        for (l, r, ramp) in span.frames(left, right) {
            let controls = if constant {
                target
            } else {
                previous.at(target, ramp)
            };
            let dry = self.noise.input(*l, *r);
            let shaped = self
                .stages
                .render(stages, rate, |count| dry.map(|x| controls.apply(x, count)));
            [*l, *r] = self
                .noise
                .output(math::mix(dry, shaped, controls.wet), precision);
        }
    }
}
