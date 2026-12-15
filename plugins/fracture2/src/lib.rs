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

#[derive(Debug)]
struct State {
    density_a: f64,
    density_b: f64,
    threshold_a: f64,
    threshold_b: f64,
    output_a: f64,
    output_b: f64,
    wet_a: f64,
    wet_b: f64,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            density_a: 1.0,
            density_b: 1.0,
            threshold_a: 0.5,
            threshold_b: 0.5,
            output_a: 1.0,
            output_b: 1.0,
            wet_a: 1.0,
            wet_b: 1.0,
            noise: noise::Stereo::default(),
        }
    }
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
        let &[
            control_drive,
            control_fractre,
            control_thresh,
            control_output,
            control_dry_wet,
        ] = params;
        self.density_a = self.density_b;
        self.density_b = f64::from(control_drive) * 10.0;
        let stages: i32 = (f64::from(control_fractre) * 8.0) as i32;
        self.threshold_a = self.threshold_b;
        self.threshold_b = f64::from(control_thresh);
        self.output_a = self.output_b;
        self.output_b = f64::from(control_output);
        self.wet_a = self.wet_b;
        self.wet_b = f64::from(control_dry_wet);
        for (left_sample, right_sample, ramp) in ramp::frames(left, right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let [mut input_sample_l, mut input_sample_r] = dry;
            let density: f64 = ramp.between(self.density_a, self.density_b);
            let threshold: f64 = ramp.between(self.threshold_a, self.threshold_b);
            let output: f64 = ramp.between(self.output_a, self.output_b);
            let wet: f64 = ramp.between(self.wet_a, self.wet_b);
            input_sample_l = phase(input_sample_l * density, stages);
            input_sample_r = phase(input_sample_r * density, stages);
            if input_sample_l > std::f64::consts::FRAC_PI_2 {
                input_sample_l = f64::sin(input_sample_l) * threshold + 1.0 * (1.0 - threshold);
            } else if input_sample_l < -std::f64::consts::FRAC_PI_2 {
                input_sample_l = f64::sin(input_sample_l) * threshold + -(1.0 - threshold);
            } else {
                input_sample_l = f64::sin(input_sample_l);
            }
            if input_sample_r > std::f64::consts::FRAC_PI_2 {
                input_sample_r = f64::sin(input_sample_r) * threshold + 1.0 * (1.0 - threshold);
            } else if input_sample_r < -std::f64::consts::FRAC_PI_2 {
                input_sample_r = f64::sin(input_sample_r) * threshold + -(1.0 - threshold);
            } else {
                input_sample_r = f64::sin(input_sample_r);
            }
            input_sample_l *= output;
            input_sample_r *= output;
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
