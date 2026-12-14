//! GrooveWear · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "GrooveWear",
    "rsgrvw",
    &[
        Parameter::new("Wear", 0.064),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    a_mid_l: [f64; 21],
    a_mid_prev_l: f64,
    b_mid_l: [f64; 21],
    b_mid_prev_l: f64,
    c_mid_l: [f64; 21],
    c_mid_prev_l: f64,
    d_mid_l: [f64; 21],
    d_mid_prev_l: f64,
    a_mid_r: [f64; 21],
    a_mid_prev_r: f64,
    b_mid_r: [f64; 21],
    b_mid_prev_r: f64,
    c_mid_r: [f64; 21],
    c_mid_prev_r: f64,
    d_mid_r: [f64; 21],
    d_mid_prev_r: f64,
    f_mid: [f64; 21],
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
        let &[control_wear, control_dry_wet] = params;
        let mut overallscale = f64::powf(f64::from(control_wear), 2.0) * 19.0 + 1.0;
        let mut gain: f64 = overallscale;
        if gain > 1.0 {
            self.f_mid[0] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[0] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[1] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[1] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[2] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[2] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[3] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[3] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[4] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[4] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[5] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[5] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[6] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[6] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[7] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[7] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[8] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[8] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[9] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[9] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[10] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[10] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[11] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[11] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[12] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[12] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[13] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[13] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[14] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[14] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[15] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[15] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[16] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[16] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[17] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[17] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[18] = 1.0;
            gain -= 1.0;
        } else {
            self.f_mid[18] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.f_mid[19] = 1.0;
        } else {
            self.f_mid[19] = gain;
        }
        if overallscale < 1.0 {
            overallscale = 1.0;
        }
        self.f_mid[0] /= overallscale;
        self.f_mid[1] /= overallscale;
        self.f_mid[2] /= overallscale;
        self.f_mid[3] /= overallscale;
        self.f_mid[4] /= overallscale;
        self.f_mid[5] /= overallscale;
        self.f_mid[6] /= overallscale;
        self.f_mid[7] /= overallscale;
        self.f_mid[8] /= overallscale;
        self.f_mid[9] /= overallscale;
        self.f_mid[10] /= overallscale;
        self.f_mid[11] /= overallscale;
        self.f_mid[12] /= overallscale;
        self.f_mid[13] /= overallscale;
        self.f_mid[14] /= overallscale;
        self.f_mid[15] /= overallscale;
        self.f_mid[16] /= overallscale;
        self.f_mid[17] /= overallscale;
        self.f_mid[18] /= overallscale;
        self.f_mid[19] /= overallscale;
        let mut accumulator_sample_l: f64;
        let mut correction_l: f64;
        let mut accumulator_sample_r: f64;
        let mut correction_r: f64;
        let [a_wet, b_wet, c_wet, d_wet] =
            crate::math::stage_mix(f64::from(control_dry_wet)).map(|gain| gain * 0.5);
        let a_dry: f64 = 1.0 - a_wet;
        let b_dry: f64 = 1.0 - b_wet;
        let c_dry: f64 = 1.0 - c_wet;
        let d_dry: f64 = 1.0 - d_wet;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            if a_wet > 0.0 {
                self.a_mid_l[19] = self.a_mid_l[18];
                self.a_mid_l[18] = self.a_mid_l[17];
                self.a_mid_l[17] = self.a_mid_l[16];
                self.a_mid_l[16] = self.a_mid_l[15];
                self.a_mid_l[15] = self.a_mid_l[14];
                self.a_mid_l[14] = self.a_mid_l[13];
                self.a_mid_l[13] = self.a_mid_l[12];
                self.a_mid_l[12] = self.a_mid_l[11];
                self.a_mid_l[11] = self.a_mid_l[10];
                self.a_mid_l[10] = self.a_mid_l[9];
                self.a_mid_l[9] = self.a_mid_l[8];
                self.a_mid_l[8] = self.a_mid_l[7];
                self.a_mid_l[7] = self.a_mid_l[6];
                self.a_mid_l[6] = self.a_mid_l[5];
                self.a_mid_l[5] = self.a_mid_l[4];
                self.a_mid_l[4] = self.a_mid_l[3];
                self.a_mid_l[3] = self.a_mid_l[2];
                self.a_mid_l[2] = self.a_mid_l[1];
                self.a_mid_l[1] = self.a_mid_l[0];
                self.a_mid_l[0] = {
                    accumulator_sample_l = input_sample_l - self.a_mid_prev_l;
                    accumulator_sample_l
                };
                accumulator_sample_l *= self.f_mid[0];
                accumulator_sample_l += self.a_mid_l[1] * self.f_mid[1];
                accumulator_sample_l += self.a_mid_l[2] * self.f_mid[2];
                accumulator_sample_l += self.a_mid_l[3] * self.f_mid[3];
                accumulator_sample_l += self.a_mid_l[4] * self.f_mid[4];
                accumulator_sample_l += self.a_mid_l[5] * self.f_mid[5];
                accumulator_sample_l += self.a_mid_l[6] * self.f_mid[6];
                accumulator_sample_l += self.a_mid_l[7] * self.f_mid[7];
                accumulator_sample_l += self.a_mid_l[8] * self.f_mid[8];
                accumulator_sample_l += self.a_mid_l[9] * self.f_mid[9];
                accumulator_sample_l += self.a_mid_l[10] * self.f_mid[10];
                accumulator_sample_l += self.a_mid_l[11] * self.f_mid[11];
                accumulator_sample_l += self.a_mid_l[12] * self.f_mid[12];
                accumulator_sample_l += self.a_mid_l[13] * self.f_mid[13];
                accumulator_sample_l += self.a_mid_l[14] * self.f_mid[14];
                accumulator_sample_l += self.a_mid_l[15] * self.f_mid[15];
                accumulator_sample_l += self.a_mid_l[16] * self.f_mid[16];
                accumulator_sample_l += self.a_mid_l[17] * self.f_mid[17];
                accumulator_sample_l += self.a_mid_l[18] * self.f_mid[18];
                accumulator_sample_l += self.a_mid_l[19] * self.f_mid[19];
                correction_l = input_sample_l - self.a_mid_prev_l - accumulator_sample_l;
                self.a_mid_prev_l = input_sample_l;
                input_sample_l -= correction_l;
                input_sample_l = input_sample_l * a_wet + dry_sample_l * a_dry;
                dry_sample_l = input_sample_l;
                self.a_mid_r[19] = self.a_mid_r[18];
                self.a_mid_r[18] = self.a_mid_r[17];
                self.a_mid_r[17] = self.a_mid_r[16];
                self.a_mid_r[16] = self.a_mid_r[15];
                self.a_mid_r[15] = self.a_mid_r[14];
                self.a_mid_r[14] = self.a_mid_r[13];
                self.a_mid_r[13] = self.a_mid_r[12];
                self.a_mid_r[12] = self.a_mid_r[11];
                self.a_mid_r[11] = self.a_mid_r[10];
                self.a_mid_r[10] = self.a_mid_r[9];
                self.a_mid_r[9] = self.a_mid_r[8];
                self.a_mid_r[8] = self.a_mid_r[7];
                self.a_mid_r[7] = self.a_mid_r[6];
                self.a_mid_r[6] = self.a_mid_r[5];
                self.a_mid_r[5] = self.a_mid_r[4];
                self.a_mid_r[4] = self.a_mid_r[3];
                self.a_mid_r[3] = self.a_mid_r[2];
                self.a_mid_r[2] = self.a_mid_r[1];
                self.a_mid_r[1] = self.a_mid_r[0];
                self.a_mid_r[0] = {
                    accumulator_sample_r = input_sample_r - self.a_mid_prev_r;
                    accumulator_sample_r
                };
                accumulator_sample_r *= self.f_mid[0];
                accumulator_sample_r += self.a_mid_r[1] * self.f_mid[1];
                accumulator_sample_r += self.a_mid_r[2] * self.f_mid[2];
                accumulator_sample_r += self.a_mid_r[3] * self.f_mid[3];
                accumulator_sample_r += self.a_mid_r[4] * self.f_mid[4];
                accumulator_sample_r += self.a_mid_r[5] * self.f_mid[5];
                accumulator_sample_r += self.a_mid_r[6] * self.f_mid[6];
                accumulator_sample_r += self.a_mid_r[7] * self.f_mid[7];
                accumulator_sample_r += self.a_mid_r[8] * self.f_mid[8];
                accumulator_sample_r += self.a_mid_r[9] * self.f_mid[9];
                accumulator_sample_r += self.a_mid_r[10] * self.f_mid[10];
                accumulator_sample_r += self.a_mid_r[11] * self.f_mid[11];
                accumulator_sample_r += self.a_mid_r[12] * self.f_mid[12];
                accumulator_sample_r += self.a_mid_r[13] * self.f_mid[13];
                accumulator_sample_r += self.a_mid_r[14] * self.f_mid[14];
                accumulator_sample_r += self.a_mid_r[15] * self.f_mid[15];
                accumulator_sample_r += self.a_mid_r[16] * self.f_mid[16];
                accumulator_sample_r += self.a_mid_r[17] * self.f_mid[17];
                accumulator_sample_r += self.a_mid_r[18] * self.f_mid[18];
                accumulator_sample_r += self.a_mid_r[19] * self.f_mid[19];
                correction_r = input_sample_r - self.a_mid_prev_r - accumulator_sample_r;
                self.a_mid_prev_r = input_sample_r;
                input_sample_r -= correction_r;
                input_sample_r = input_sample_r * a_wet + dry_sample_r * a_dry;
                dry_sample_r = input_sample_r;
            }
            if b_wet > 0.0 {
                self.b_mid_l[19] = self.b_mid_l[18];
                self.b_mid_l[18] = self.b_mid_l[17];
                self.b_mid_l[17] = self.b_mid_l[16];
                self.b_mid_l[16] = self.b_mid_l[15];
                self.b_mid_l[15] = self.b_mid_l[14];
                self.b_mid_l[14] = self.b_mid_l[13];
                self.b_mid_l[13] = self.b_mid_l[12];
                self.b_mid_l[12] = self.b_mid_l[11];
                self.b_mid_l[11] = self.b_mid_l[10];
                self.b_mid_l[10] = self.b_mid_l[9];
                self.b_mid_l[9] = self.b_mid_l[8];
                self.b_mid_l[8] = self.b_mid_l[7];
                self.b_mid_l[7] = self.b_mid_l[6];
                self.b_mid_l[6] = self.b_mid_l[5];
                self.b_mid_l[5] = self.b_mid_l[4];
                self.b_mid_l[4] = self.b_mid_l[3];
                self.b_mid_l[3] = self.b_mid_l[2];
                self.b_mid_l[2] = self.b_mid_l[1];
                self.b_mid_l[1] = self.b_mid_l[0];
                self.b_mid_l[0] = {
                    accumulator_sample_l = input_sample_l - self.b_mid_prev_l;
                    accumulator_sample_l
                };
                accumulator_sample_l *= self.f_mid[0];
                accumulator_sample_l += self.b_mid_l[1] * self.f_mid[1];
                accumulator_sample_l += self.b_mid_l[2] * self.f_mid[2];
                accumulator_sample_l += self.b_mid_l[3] * self.f_mid[3];
                accumulator_sample_l += self.b_mid_l[4] * self.f_mid[4];
                accumulator_sample_l += self.b_mid_l[5] * self.f_mid[5];
                accumulator_sample_l += self.b_mid_l[6] * self.f_mid[6];
                accumulator_sample_l += self.b_mid_l[7] * self.f_mid[7];
                accumulator_sample_l += self.b_mid_l[8] * self.f_mid[8];
                accumulator_sample_l += self.b_mid_l[9] * self.f_mid[9];
                accumulator_sample_l += self.b_mid_l[10] * self.f_mid[10];
                accumulator_sample_l += self.b_mid_l[11] * self.f_mid[11];
                accumulator_sample_l += self.b_mid_l[12] * self.f_mid[12];
                accumulator_sample_l += self.b_mid_l[13] * self.f_mid[13];
                accumulator_sample_l += self.b_mid_l[14] * self.f_mid[14];
                accumulator_sample_l += self.b_mid_l[15] * self.f_mid[15];
                accumulator_sample_l += self.b_mid_l[16] * self.f_mid[16];
                accumulator_sample_l += self.b_mid_l[17] * self.f_mid[17];
                accumulator_sample_l += self.b_mid_l[18] * self.f_mid[18];
                accumulator_sample_l += self.b_mid_l[19] * self.f_mid[19];
                correction_l = input_sample_l - self.b_mid_prev_l - accumulator_sample_l;
                self.b_mid_prev_l = input_sample_l;
                input_sample_l -= correction_l;
                input_sample_l = input_sample_l * b_wet + dry_sample_l * b_dry;
                dry_sample_l = input_sample_l;
                self.b_mid_r[19] = self.b_mid_r[18];
                self.b_mid_r[18] = self.b_mid_r[17];
                self.b_mid_r[17] = self.b_mid_r[16];
                self.b_mid_r[16] = self.b_mid_r[15];
                self.b_mid_r[15] = self.b_mid_r[14];
                self.b_mid_r[14] = self.b_mid_r[13];
                self.b_mid_r[13] = self.b_mid_r[12];
                self.b_mid_r[12] = self.b_mid_r[11];
                self.b_mid_r[11] = self.b_mid_r[10];
                self.b_mid_r[10] = self.b_mid_r[9];
                self.b_mid_r[9] = self.b_mid_r[8];
                self.b_mid_r[8] = self.b_mid_r[7];
                self.b_mid_r[7] = self.b_mid_r[6];
                self.b_mid_r[6] = self.b_mid_r[5];
                self.b_mid_r[5] = self.b_mid_r[4];
                self.b_mid_r[4] = self.b_mid_r[3];
                self.b_mid_r[3] = self.b_mid_r[2];
                self.b_mid_r[2] = self.b_mid_r[1];
                self.b_mid_r[1] = self.b_mid_r[0];
                self.b_mid_r[0] = {
                    accumulator_sample_r = input_sample_r - self.b_mid_prev_r;
                    accumulator_sample_r
                };
                accumulator_sample_r *= self.f_mid[0];
                accumulator_sample_r += self.b_mid_r[1] * self.f_mid[1];
                accumulator_sample_r += self.b_mid_r[2] * self.f_mid[2];
                accumulator_sample_r += self.b_mid_r[3] * self.f_mid[3];
                accumulator_sample_r += self.b_mid_r[4] * self.f_mid[4];
                accumulator_sample_r += self.b_mid_r[5] * self.f_mid[5];
                accumulator_sample_r += self.b_mid_r[6] * self.f_mid[6];
                accumulator_sample_r += self.b_mid_r[7] * self.f_mid[7];
                accumulator_sample_r += self.b_mid_r[8] * self.f_mid[8];
                accumulator_sample_r += self.b_mid_r[9] * self.f_mid[9];
                accumulator_sample_r += self.b_mid_r[10] * self.f_mid[10];
                accumulator_sample_r += self.b_mid_r[11] * self.f_mid[11];
                accumulator_sample_r += self.b_mid_r[12] * self.f_mid[12];
                accumulator_sample_r += self.b_mid_r[13] * self.f_mid[13];
                accumulator_sample_r += self.b_mid_r[14] * self.f_mid[14];
                accumulator_sample_r += self.b_mid_r[15] * self.f_mid[15];
                accumulator_sample_r += self.b_mid_r[16] * self.f_mid[16];
                accumulator_sample_r += self.b_mid_r[17] * self.f_mid[17];
                accumulator_sample_r += self.b_mid_r[18] * self.f_mid[18];
                accumulator_sample_r += self.b_mid_r[19] * self.f_mid[19];
                correction_r = input_sample_r - self.b_mid_prev_r - accumulator_sample_r;
                self.b_mid_prev_r = input_sample_r;
                input_sample_r -= correction_r;
                input_sample_r = input_sample_r * b_wet + dry_sample_r * b_dry;
                dry_sample_r = input_sample_r;
            }
            if c_wet > 0.0 {
                self.c_mid_l[19] = self.c_mid_l[18];
                self.c_mid_l[18] = self.c_mid_l[17];
                self.c_mid_l[17] = self.c_mid_l[16];
                self.c_mid_l[16] = self.c_mid_l[15];
                self.c_mid_l[15] = self.c_mid_l[14];
                self.c_mid_l[14] = self.c_mid_l[13];
                self.c_mid_l[13] = self.c_mid_l[12];
                self.c_mid_l[12] = self.c_mid_l[11];
                self.c_mid_l[11] = self.c_mid_l[10];
                self.c_mid_l[10] = self.c_mid_l[9];
                self.c_mid_l[9] = self.c_mid_l[8];
                self.c_mid_l[8] = self.c_mid_l[7];
                self.c_mid_l[7] = self.c_mid_l[6];
                self.c_mid_l[6] = self.c_mid_l[5];
                self.c_mid_l[5] = self.c_mid_l[4];
                self.c_mid_l[4] = self.c_mid_l[3];
                self.c_mid_l[3] = self.c_mid_l[2];
                self.c_mid_l[2] = self.c_mid_l[1];
                self.c_mid_l[1] = self.c_mid_l[0];
                self.c_mid_l[0] = {
                    accumulator_sample_l = input_sample_l - self.c_mid_prev_l;
                    accumulator_sample_l
                };
                accumulator_sample_l *= self.f_mid[0];
                accumulator_sample_l += self.c_mid_l[1] * self.f_mid[1];
                accumulator_sample_l += self.c_mid_l[2] * self.f_mid[2];
                accumulator_sample_l += self.c_mid_l[3] * self.f_mid[3];
                accumulator_sample_l += self.c_mid_l[4] * self.f_mid[4];
                accumulator_sample_l += self.c_mid_l[5] * self.f_mid[5];
                accumulator_sample_l += self.c_mid_l[6] * self.f_mid[6];
                accumulator_sample_l += self.c_mid_l[7] * self.f_mid[7];
                accumulator_sample_l += self.c_mid_l[8] * self.f_mid[8];
                accumulator_sample_l += self.c_mid_l[9] * self.f_mid[9];
                accumulator_sample_l += self.c_mid_l[10] * self.f_mid[10];
                accumulator_sample_l += self.c_mid_l[11] * self.f_mid[11];
                accumulator_sample_l += self.c_mid_l[12] * self.f_mid[12];
                accumulator_sample_l += self.c_mid_l[13] * self.f_mid[13];
                accumulator_sample_l += self.c_mid_l[14] * self.f_mid[14];
                accumulator_sample_l += self.c_mid_l[15] * self.f_mid[15];
                accumulator_sample_l += self.c_mid_l[16] * self.f_mid[16];
                accumulator_sample_l += self.c_mid_l[17] * self.f_mid[17];
                accumulator_sample_l += self.c_mid_l[18] * self.f_mid[18];
                accumulator_sample_l += self.c_mid_l[19] * self.f_mid[19];
                correction_l = input_sample_l - self.c_mid_prev_l - accumulator_sample_l;
                self.c_mid_prev_l = input_sample_l;
                input_sample_l -= correction_l;
                input_sample_l = input_sample_l * c_wet + dry_sample_l * c_dry;
                dry_sample_l = input_sample_l;
                self.c_mid_r[19] = self.c_mid_r[18];
                self.c_mid_r[18] = self.c_mid_r[17];
                self.c_mid_r[17] = self.c_mid_r[16];
                self.c_mid_r[16] = self.c_mid_r[15];
                self.c_mid_r[15] = self.c_mid_r[14];
                self.c_mid_r[14] = self.c_mid_r[13];
                self.c_mid_r[13] = self.c_mid_r[12];
                self.c_mid_r[12] = self.c_mid_r[11];
                self.c_mid_r[11] = self.c_mid_r[10];
                self.c_mid_r[10] = self.c_mid_r[9];
                self.c_mid_r[9] = self.c_mid_r[8];
                self.c_mid_r[8] = self.c_mid_r[7];
                self.c_mid_r[7] = self.c_mid_r[6];
                self.c_mid_r[6] = self.c_mid_r[5];
                self.c_mid_r[5] = self.c_mid_r[4];
                self.c_mid_r[4] = self.c_mid_r[3];
                self.c_mid_r[3] = self.c_mid_r[2];
                self.c_mid_r[2] = self.c_mid_r[1];
                self.c_mid_r[1] = self.c_mid_r[0];
                self.c_mid_r[0] = {
                    accumulator_sample_r = input_sample_r - self.c_mid_prev_r;
                    accumulator_sample_r
                };
                accumulator_sample_r *= self.f_mid[0];
                accumulator_sample_r += self.c_mid_r[1] * self.f_mid[1];
                accumulator_sample_r += self.c_mid_r[2] * self.f_mid[2];
                accumulator_sample_r += self.c_mid_r[3] * self.f_mid[3];
                accumulator_sample_r += self.c_mid_r[4] * self.f_mid[4];
                accumulator_sample_r += self.c_mid_r[5] * self.f_mid[5];
                accumulator_sample_r += self.c_mid_r[6] * self.f_mid[6];
                accumulator_sample_r += self.c_mid_r[7] * self.f_mid[7];
                accumulator_sample_r += self.c_mid_r[8] * self.f_mid[8];
                accumulator_sample_r += self.c_mid_r[9] * self.f_mid[9];
                accumulator_sample_r += self.c_mid_r[10] * self.f_mid[10];
                accumulator_sample_r += self.c_mid_r[11] * self.f_mid[11];
                accumulator_sample_r += self.c_mid_r[12] * self.f_mid[12];
                accumulator_sample_r += self.c_mid_r[13] * self.f_mid[13];
                accumulator_sample_r += self.c_mid_r[14] * self.f_mid[14];
                accumulator_sample_r += self.c_mid_r[15] * self.f_mid[15];
                accumulator_sample_r += self.c_mid_r[16] * self.f_mid[16];
                accumulator_sample_r += self.c_mid_r[17] * self.f_mid[17];
                accumulator_sample_r += self.c_mid_r[18] * self.f_mid[18];
                accumulator_sample_r += self.c_mid_r[19] * self.f_mid[19];
                correction_r = input_sample_r - self.c_mid_prev_r - accumulator_sample_r;
                self.c_mid_prev_r = input_sample_r;
                input_sample_r -= correction_r;
                input_sample_r = input_sample_r * c_wet + dry_sample_r * c_dry;
                dry_sample_r = input_sample_r;
            }
            if d_wet > 0.0 {
                self.d_mid_l[19] = self.d_mid_l[18];
                self.d_mid_l[18] = self.d_mid_l[17];
                self.d_mid_l[17] = self.d_mid_l[16];
                self.d_mid_l[16] = self.d_mid_l[15];
                self.d_mid_l[15] = self.d_mid_l[14];
                self.d_mid_l[14] = self.d_mid_l[13];
                self.d_mid_l[13] = self.d_mid_l[12];
                self.d_mid_l[12] = self.d_mid_l[11];
                self.d_mid_l[11] = self.d_mid_l[10];
                self.d_mid_l[10] = self.d_mid_l[9];
                self.d_mid_l[9] = self.d_mid_l[8];
                self.d_mid_l[8] = self.d_mid_l[7];
                self.d_mid_l[7] = self.d_mid_l[6];
                self.d_mid_l[6] = self.d_mid_l[5];
                self.d_mid_l[5] = self.d_mid_l[4];
                self.d_mid_l[4] = self.d_mid_l[3];
                self.d_mid_l[3] = self.d_mid_l[2];
                self.d_mid_l[2] = self.d_mid_l[1];
                self.d_mid_l[1] = self.d_mid_l[0];
                self.d_mid_l[0] = {
                    accumulator_sample_l = input_sample_l - self.d_mid_prev_l;
                    accumulator_sample_l
                };
                accumulator_sample_l *= self.f_mid[0];
                accumulator_sample_l += self.d_mid_l[1] * self.f_mid[1];
                accumulator_sample_l += self.d_mid_l[2] * self.f_mid[2];
                accumulator_sample_l += self.d_mid_l[3] * self.f_mid[3];
                accumulator_sample_l += self.d_mid_l[4] * self.f_mid[4];
                accumulator_sample_l += self.d_mid_l[5] * self.f_mid[5];
                accumulator_sample_l += self.d_mid_l[6] * self.f_mid[6];
                accumulator_sample_l += self.d_mid_l[7] * self.f_mid[7];
                accumulator_sample_l += self.d_mid_l[8] * self.f_mid[8];
                accumulator_sample_l += self.d_mid_l[9] * self.f_mid[9];
                accumulator_sample_l += self.d_mid_l[10] * self.f_mid[10];
                accumulator_sample_l += self.d_mid_l[11] * self.f_mid[11];
                accumulator_sample_l += self.d_mid_l[12] * self.f_mid[12];
                accumulator_sample_l += self.d_mid_l[13] * self.f_mid[13];
                accumulator_sample_l += self.d_mid_l[14] * self.f_mid[14];
                accumulator_sample_l += self.d_mid_l[15] * self.f_mid[15];
                accumulator_sample_l += self.d_mid_l[16] * self.f_mid[16];
                accumulator_sample_l += self.d_mid_l[17] * self.f_mid[17];
                accumulator_sample_l += self.d_mid_l[18] * self.f_mid[18];
                accumulator_sample_l += self.d_mid_l[19] * self.f_mid[19];
                correction_l = input_sample_l - self.d_mid_prev_l - accumulator_sample_l;
                self.d_mid_prev_l = input_sample_l;
                input_sample_l -= correction_l;
                input_sample_l = input_sample_l * d_wet + dry_sample_l * d_dry;

                self.d_mid_r[19] = self.d_mid_r[18];
                self.d_mid_r[18] = self.d_mid_r[17];
                self.d_mid_r[17] = self.d_mid_r[16];
                self.d_mid_r[16] = self.d_mid_r[15];
                self.d_mid_r[15] = self.d_mid_r[14];
                self.d_mid_r[14] = self.d_mid_r[13];
                self.d_mid_r[13] = self.d_mid_r[12];
                self.d_mid_r[12] = self.d_mid_r[11];
                self.d_mid_r[11] = self.d_mid_r[10];
                self.d_mid_r[10] = self.d_mid_r[9];
                self.d_mid_r[9] = self.d_mid_r[8];
                self.d_mid_r[8] = self.d_mid_r[7];
                self.d_mid_r[7] = self.d_mid_r[6];
                self.d_mid_r[6] = self.d_mid_r[5];
                self.d_mid_r[5] = self.d_mid_r[4];
                self.d_mid_r[4] = self.d_mid_r[3];
                self.d_mid_r[3] = self.d_mid_r[2];
                self.d_mid_r[2] = self.d_mid_r[1];
                self.d_mid_r[1] = self.d_mid_r[0];
                self.d_mid_r[0] = {
                    accumulator_sample_r = input_sample_r - self.d_mid_prev_r;
                    accumulator_sample_r
                };
                accumulator_sample_r *= self.f_mid[0];
                accumulator_sample_r += self.d_mid_r[1] * self.f_mid[1];
                accumulator_sample_r += self.d_mid_r[2] * self.f_mid[2];
                accumulator_sample_r += self.d_mid_r[3] * self.f_mid[3];
                accumulator_sample_r += self.d_mid_r[4] * self.f_mid[4];
                accumulator_sample_r += self.d_mid_r[5] * self.f_mid[5];
                accumulator_sample_r += self.d_mid_r[6] * self.f_mid[6];
                accumulator_sample_r += self.d_mid_r[7] * self.f_mid[7];
                accumulator_sample_r += self.d_mid_r[8] * self.f_mid[8];
                accumulator_sample_r += self.d_mid_r[9] * self.f_mid[9];
                accumulator_sample_r += self.d_mid_r[10] * self.f_mid[10];
                accumulator_sample_r += self.d_mid_r[11] * self.f_mid[11];
                accumulator_sample_r += self.d_mid_r[12] * self.f_mid[12];
                accumulator_sample_r += self.d_mid_r[13] * self.f_mid[13];
                accumulator_sample_r += self.d_mid_r[14] * self.f_mid[14];
                accumulator_sample_r += self.d_mid_r[15] * self.f_mid[15];
                accumulator_sample_r += self.d_mid_r[16] * self.f_mid[16];
                accumulator_sample_r += self.d_mid_r[17] * self.f_mid[17];
                accumulator_sample_r += self.d_mid_r[18] * self.f_mid[18];
                accumulator_sample_r += self.d_mid_r[19] * self.f_mid[19];
                correction_r = input_sample_r - self.d_mid_prev_r - accumulator_sample_r;
                self.d_mid_prev_r = input_sample_r;
                input_sample_r -= correction_r;
                input_sample_r = input_sample_r * d_wet + dry_sample_r * d_dry;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
