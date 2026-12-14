//! Average · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Average",
    "rsaver",
    &[
        Parameter::new("Average", 0.0)
            .linear(1.0, 10.0)
            .unit("taps"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    b_l: [f64; 11],
    f: [f64; 11],
    b_r: [f64; 11],
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_average, control_dry_wet] = params;
        let mut correction_sample: f64;
        let mut accumulator_sample_l: f64;
        let mut accumulator_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut overallscale = f64::from(control_average) * 9.0 + 1.0;
        let wet = f64::from(control_dry_wet);
        let mut gain: f64 = overallscale;
        if gain > 1.0 {
            self.f[0] = 1.0;
            gain -= 1.0;
        } else {
            self.f[0] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[1] = 1.0;
            gain -= 1.0;
        } else {
            self.f[1] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[2] = 1.0;
            gain -= 1.0;
        } else {
            self.f[2] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[3] = 1.0;
            gain -= 1.0;
        } else {
            self.f[3] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[4] = 1.0;
            gain -= 1.0;
        } else {
            self.f[4] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[5] = 1.0;
            gain -= 1.0;
        } else {
            self.f[5] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[6] = 1.0;
            gain -= 1.0;
        } else {
            self.f[6] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[7] = 1.0;
            gain -= 1.0;
        } else {
            self.f[7] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[8] = 1.0;
            gain -= 1.0;
        } else {
            self.f[8] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[9] = 1.0;
        } else {
            self.f[9] = gain;
        }
        if overallscale < 1.0 {
            overallscale = 1.0;
        }
        self.f[0] /= overallscale;
        self.f[1] /= overallscale;
        self.f[2] /= overallscale;
        self.f[3] /= overallscale;
        self.f[4] /= overallscale;
        self.f[5] /= overallscale;
        self.f[6] /= overallscale;
        self.f[7] /= overallscale;
        self.f[8] /= overallscale;
        self.f[9] /= overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            self.b_l[9] = self.b_l[8];
            self.b_l[8] = self.b_l[7];
            self.b_l[7] = self.b_l[6];
            self.b_l[6] = self.b_l[5];
            self.b_l[5] = self.b_l[4];
            self.b_l[4] = self.b_l[3];
            self.b_l[3] = self.b_l[2];
            self.b_l[2] = self.b_l[1];
            self.b_l[1] = self.b_l[0];
            self.b_l[0] = {
                accumulator_sample_l = input_sample_l;
                accumulator_sample_l
            };
            self.b_r[9] = self.b_r[8];
            self.b_r[8] = self.b_r[7];
            self.b_r[7] = self.b_r[6];
            self.b_r[6] = self.b_r[5];
            self.b_r[5] = self.b_r[4];
            self.b_r[4] = self.b_r[3];
            self.b_r[3] = self.b_r[2];
            self.b_r[2] = self.b_r[1];
            self.b_r[1] = self.b_r[0];
            self.b_r[0] = {
                accumulator_sample_r = input_sample_r;
                accumulator_sample_r
            };
            accumulator_sample_l *= self.f[0];
            accumulator_sample_l += self.b_l[1] * self.f[1];
            accumulator_sample_l += self.b_l[2] * self.f[2];
            accumulator_sample_l += self.b_l[3] * self.f[3];
            accumulator_sample_l += self.b_l[4] * self.f[4];
            accumulator_sample_l += self.b_l[5] * self.f[5];
            accumulator_sample_l += self.b_l[6] * self.f[6];
            accumulator_sample_l += self.b_l[7] * self.f[7];
            accumulator_sample_l += self.b_l[8] * self.f[8];
            accumulator_sample_l += self.b_l[9] * self.f[9];
            accumulator_sample_r *= self.f[0];
            accumulator_sample_r += self.b_r[1] * self.f[1];
            accumulator_sample_r += self.b_r[2] * self.f[2];
            accumulator_sample_r += self.b_r[3] * self.f[3];
            accumulator_sample_r += self.b_r[4] * self.f[4];
            accumulator_sample_r += self.b_r[5] * self.f[5];
            accumulator_sample_r += self.b_r[6] * self.f[6];
            accumulator_sample_r += self.b_r[7] * self.f[7];
            accumulator_sample_r += self.b_r[8] * self.f[8];
            accumulator_sample_r += self.b_r[9] * self.f[9];
            correction_sample = input_sample_l - accumulator_sample_l;
            input_sample_l -= correction_sample;
            correction_sample = input_sample_r - accumulator_sample_r;
            input_sample_r -= correction_sample;
            if wet < 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
