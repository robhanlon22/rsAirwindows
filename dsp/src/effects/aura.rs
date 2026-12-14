//! Aura · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Aura",
    "rsaura",
    &[
        Parameter::new("Voicing", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    last_sample_l: f64,
    previous_velocity_l: f64,
    last_sample_r: f64,
    previous_velocity_r: f64,
    b_l: [f64; 21],
    b_r: [f64; 21],
    f: [f64; 21],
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
        let &[control_voicing, control_dry_wet] = params;
        let mut correction_l: f64;
        let mut correction_r: f64;
        let mut accumulator_sample_l: f64;
        let mut accumulator_sample_r: f64;
        let mut velocity_l: f64;
        let mut velocity_r: f64;
        let mut trim = f64::from(control_voicing);
        let wet = f64::from(control_dry_wet);
        let mut overallscale: f64 = trim * 10.0;
        let mut gain: f64 = overallscale + f64::powf(wet, 3.0) * 0.187859642462067;
        trim *= 1.0 - f64::powf(wet, 3.0) * 0.187859642462067;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        if gain < 1.0 {
            gain = 1.0;
        }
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
            gain -= 1.0;
        } else {
            self.f[9] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[10] = 1.0;
            gain -= 1.0;
        } else {
            self.f[10] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[11] = 1.0;
            gain -= 1.0;
        } else {
            self.f[11] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[12] = 1.0;
            gain -= 1.0;
        } else {
            self.f[12] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[13] = 1.0;
            gain -= 1.0;
        } else {
            self.f[13] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[14] = 1.0;
            gain -= 1.0;
        } else {
            self.f[14] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[15] = 1.0;
            gain -= 1.0;
        } else {
            self.f[15] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[16] = 1.0;
            gain -= 1.0;
        } else {
            self.f[16] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[17] = 1.0;
            gain -= 1.0;
        } else {
            self.f[17] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[18] = 1.0;
            gain -= 1.0;
        } else {
            self.f[18] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f[19] = 1.0;
        } else {
            self.f[19] = gain;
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
        self.f[10] /= overallscale;
        self.f[11] /= overallscale;
        self.f[12] /= overallscale;
        self.f[13] /= overallscale;
        self.f[14] /= overallscale;
        self.f[15] /= overallscale;
        self.f[16] /= overallscale;
        self.f[17] /= overallscale;
        self.f[18] /= overallscale;
        self.f[19] /= overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            velocity_l = self.last_sample_l - input_sample_l;
            correction_l = self.previous_velocity_l - velocity_l;
            self.b_l[19] = self.b_l[18];
            self.b_l[18] = self.b_l[17];
            self.b_l[17] = self.b_l[16];
            self.b_l[16] = self.b_l[15];
            self.b_l[15] = self.b_l[14];
            self.b_l[14] = self.b_l[13];
            self.b_l[13] = self.b_l[12];
            self.b_l[12] = self.b_l[11];
            self.b_l[11] = self.b_l[10];
            self.b_l[10] = self.b_l[9];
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
                accumulator_sample_l = correction_l;
                accumulator_sample_l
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
            accumulator_sample_l += self.b_l[10] * self.f[10];
            accumulator_sample_l += self.b_l[11] * self.f[11];
            accumulator_sample_l += self.b_l[12] * self.f[12];
            accumulator_sample_l += self.b_l[13] * self.f[13];
            accumulator_sample_l += self.b_l[14] * self.f[14];
            accumulator_sample_l += self.b_l[15] * self.f[15];
            accumulator_sample_l += self.b_l[16] * self.f[16];
            accumulator_sample_l += self.b_l[17] * self.f[17];
            accumulator_sample_l += self.b_l[18] * self.f[18];
            accumulator_sample_l += self.b_l[19] * self.f[19];
            velocity_l = self.previous_velocity_l + accumulator_sample_l;
            input_sample_l = self.last_sample_l + velocity_l;
            self.last_sample_l = input_sample_l;
            self.previous_velocity_l = -velocity_l * f64::powf(trim, 2.0);
            velocity_r = self.last_sample_r - input_sample_r;
            correction_r = self.previous_velocity_r - velocity_r;
            self.b_r[19] = self.b_r[18];
            self.b_r[18] = self.b_r[17];
            self.b_r[17] = self.b_r[16];
            self.b_r[16] = self.b_r[15];
            self.b_r[15] = self.b_r[14];
            self.b_r[14] = self.b_r[13];
            self.b_r[13] = self.b_r[12];
            self.b_r[12] = self.b_r[11];
            self.b_r[11] = self.b_r[10];
            self.b_r[10] = self.b_r[9];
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
                accumulator_sample_r = correction_r;
                accumulator_sample_r
            };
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
            accumulator_sample_r += self.b_r[10] * self.f[10];
            accumulator_sample_r += self.b_r[11] * self.f[11];
            accumulator_sample_r += self.b_r[12] * self.f[12];
            accumulator_sample_r += self.b_r[13] * self.f[13];
            accumulator_sample_r += self.b_r[14] * self.f[14];
            accumulator_sample_r += self.b_r[15] * self.f[15];
            accumulator_sample_r += self.b_r[16] * self.f[16];
            accumulator_sample_r += self.b_r[17] * self.f[17];
            accumulator_sample_r += self.b_r[18] * self.f[18];
            accumulator_sample_r += self.b_r[19] * self.f[19];
            velocity_r = self.previous_velocity_r + accumulator_sample_r;
            input_sample_r = self.last_sample_r + velocity_r;
            self.last_sample_r = input_sample_r;
            self.previous_velocity_r = -velocity_r * f64::powf(trim, 2.0);
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
