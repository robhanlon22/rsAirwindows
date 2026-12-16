//! Fracture2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise, ramp};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Fracture2",
    "rsfrad",
    &[
        Parameter::new("Drive", 0.1),
        Parameter::new("Fractre", 0.0).curve(|x| (x * 8.0).trunc()),
        Parameter::new("Thresh", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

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

impl Default for Controls {
    fn default() -> Self {
        Self {
            density: 1.0,
            threshold: 0.5,
            output: 1.0,
            wet: 1.0,
        }
    }
}

impl Controls {
    fn at(self, target: Self, ramp: ramp::Ramp) -> Self {
        // A rounding error in a constant gain can change the sign of
        // the final sine after eight rounds of phase multiplication.
        let interpolate = |from, to| {
            if from == to {
                to
            } else {
                ramp.between(from, to)
            }
        };
        Self {
            density: interpolate(self.density, target.density),
            threshold: interpolate(self.threshold, target.threshold),
            output: interpolate(self.output, target.output),
            wet: interpolate(self.wet, target.wet),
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
    controls: Controls,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, fracture, threshold, output, wet] = params.map(f64::from);
        let stages = (fracture * 8.0) as i32;
        let previous = self.controls;
        self.controls = Controls {
            density: drive * 10.0,
            threshold,
            output,
            wet,
        };
        let constant = left.len() == 1 || previous == self.controls;
        for (l, r, ramp) in ramp::frames(left, right) {
            let controls = if constant {
                self.controls
            } else {
                previous.at(self.controls, ramp)
            };
            let dry = self.noise.input(*l, *r);
            let shaped = dry.map(|x| controls.apply(x, stages));
            [*l, *r] = self
                .noise
                .output(math::mix(dry, shaped, controls.wet), precision);
        }
    }
}
