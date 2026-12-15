//! ResEQ · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

// Only the resonant taps use past samples. The dry path mixes in the current frame.
/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ResEQ",
    "rsreso",
    &[
        Parameter::new("Reso 1", 0.0),
        Parameter::new("Reso 2", 0.0),
        Parameter::new("Reso 3", 0.0),
        Parameter::new("Reso 4", 0.0),
        Parameter::new("Reso 5", 0.0),
        Parameter::new("Reso 6", 0.0),
        Parameter::new("Reso 7", 0.0),
        Parameter::new("Reso 8", 0.0),
        Parameter::new("Dry/Wet", 0.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: noise::Stereo,
    b_l: [f64; 61],
    f_l: [f64; 61],
    b_r: [f64; 61],
    f_r: [f64; 61],
    framenumber: i32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: noise::Stereo::default(),
            b_l: [0.0; 61],
            f_l: [0.0; 61],
            b_r: [0.0; 61],
            f_r: [0.0; 61],
            framenumber: 0,
        }
    }
}

impl Kernel<9> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 9],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_reso_1,
            control_reso_2,
            control_reso_3,
            control_reso_4,
            control_reso_5,
            control_reso_6,
            control_reso_7,
            control_reso_8,
            control_dry_wet,
        ] = params;
        let overallscale = math::scale(sample_rate);
        let mut v1 = f64::from(control_reso_1);
        let mut v2 = f64::from(control_reso_2);
        let mut v3 = f64::from(control_reso_3);
        let mut v4 = f64::from(control_reso_4);
        let mut v5 = f64::from(control_reso_5);
        let mut v6 = f64::from(control_reso_6);
        let mut v7 = f64::from(control_reso_7);
        let mut v8 = f64::from(control_reso_8);
        let f1 = f64::powf(v1, 2.0);
        let f2 = f64::powf(v2, 2.0);
        let f3 = f64::powf(v3, 2.0);
        let f4 = f64::powf(v4, 2.0);
        let f5 = f64::powf(v5, 2.0);
        let f6 = f64::powf(v6, 2.0);
        let f7 = f64::powf(v7, 2.0);
        let f8 = f64::powf(v8, 2.0);
        let wet = f64::from(control_dry_wet);
        let mut falloff: f64;
        v1 += 0.2;
        v2 += 0.2;
        v3 += 0.2;
        v4 += 0.2;
        v5 += 0.2;
        v6 += 0.2;
        v7 += 0.2;
        v8 += 0.2;
        v1 /= overallscale;
        v2 /= overallscale;
        v3 /= overallscale;
        v4 /= overallscale;
        v5 /= overallscale;
        v6 /= overallscale;
        v7 /= overallscale;
        v8 /= overallscale;
        self.framenumber = i32::wrapping_add(self.framenumber, 1);
        if self.framenumber > 59 {
            self.framenumber = 1;
        }
        falloff = f64::sin(f64::from(self.framenumber) / 19.098992);
        self.f_l[self.framenumber as usize] = 0.0;
        if f64::from(self.framenumber) * f1 < 1.57079633 {
            self.f_l[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f1 * 2.0) * falloff * v1;
        } else {
            self.f_l[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f1) * falloff * v1;
        }
        if f64::from(self.framenumber) * f2 < 1.57079633 {
            self.f_l[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f2 * 2.0) * falloff * v2;
        } else {
            self.f_l[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f2) * falloff * v2;
        }
        if f64::from(self.framenumber) * f3 < 1.57079633 {
            self.f_l[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f3 * 2.0) * falloff * v3;
        } else {
            self.f_l[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f3) * falloff * v3;
        }
        if f64::from(self.framenumber) * f4 < 1.57079633 {
            self.f_l[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f4 * 2.0) * falloff * v4;
        } else {
            self.f_l[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f4) * falloff * v4;
        }
        if f64::from(self.framenumber) * f5 < 1.57079633 {
            self.f_l[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f5 * 2.0) * falloff * v5;
        } else {
            self.f_l[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f5) * falloff * v5;
        }
        if f64::from(self.framenumber) * f6 < 1.57079633 {
            self.f_l[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f6 * 2.0) * falloff * v6;
        } else {
            self.f_l[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f6) * falloff * v6;
        }
        if f64::from(self.framenumber) * f7 < 1.57079633 {
            self.f_l[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f7 * 2.0) * falloff * v7;
        } else {
            self.f_l[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f7) * falloff * v7;
        }
        if f64::from(self.framenumber) * f8 < 1.57079633 {
            self.f_l[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f8 * 2.0) * falloff * v8;
        } else {
            self.f_l[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f8) * falloff * v8;
        }
        self.f_r[self.framenumber as usize] = 0.0;
        if f64::from(self.framenumber) * f1 < 1.57079633 {
            self.f_r[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f1 * 2.0) * falloff * v1;
        } else {
            self.f_r[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f1) * falloff * v1;
        }
        if f64::from(self.framenumber) * f2 < 1.57079633 {
            self.f_r[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f2 * 2.0) * falloff * v2;
        } else {
            self.f_r[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f2) * falloff * v2;
        }
        if f64::from(self.framenumber) * f3 < 1.57079633 {
            self.f_r[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f3 * 2.0) * falloff * v3;
        } else {
            self.f_r[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f3) * falloff * v3;
        }
        if f64::from(self.framenumber) * f4 < 1.57079633 {
            self.f_r[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f4 * 2.0) * falloff * v4;
        } else {
            self.f_r[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f4) * falloff * v4;
        }
        if f64::from(self.framenumber) * f5 < 1.57079633 {
            self.f_r[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f5 * 2.0) * falloff * v5;
        } else {
            self.f_r[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f5) * falloff * v5;
        }
        if f64::from(self.framenumber) * f6 < 1.57079633 {
            self.f_r[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f6 * 2.0) * falloff * v6;
        } else {
            self.f_r[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f6) * falloff * v6;
        }
        if f64::from(self.framenumber) * f7 < 1.57079633 {
            self.f_r[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f7 * 2.0) * falloff * v7;
        } else {
            self.f_r[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f7) * falloff * v7;
        }
        if f64::from(self.framenumber) * f8 < 1.57079633 {
            self.f_r[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f8 * 2.0) * falloff * v8;
        } else {
            self.f_r[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f8) * falloff * v8;
        }
        self.framenumber = i32::wrapping_add(self.framenumber, 1);
        if self.framenumber > 59 {
            self.framenumber = 1;
        }
        falloff = f64::sin(f64::from(self.framenumber) / 19.098992);
        self.f_l[self.framenumber as usize] = 0.0;
        if f64::from(self.framenumber) * f1 < 1.57079633 {
            self.f_l[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f1 * 2.0) * falloff * v1;
        } else {
            self.f_l[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f1) * falloff * v1;
        }
        if f64::from(self.framenumber) * f2 < 1.57079633 {
            self.f_l[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f2 * 2.0) * falloff * v2;
        } else {
            self.f_l[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f2) * falloff * v2;
        }
        if f64::from(self.framenumber) * f3 < 1.57079633 {
            self.f_l[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f3 * 2.0) * falloff * v3;
        } else {
            self.f_l[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f3) * falloff * v3;
        }
        if f64::from(self.framenumber) * f4 < 1.57079633 {
            self.f_l[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f4 * 2.0) * falloff * v4;
        } else {
            self.f_l[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f4) * falloff * v4;
        }
        if f64::from(self.framenumber) * f5 < 1.57079633 {
            self.f_l[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f5 * 2.0) * falloff * v5;
        } else {
            self.f_l[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f5) * falloff * v5;
        }
        if f64::from(self.framenumber) * f6 < 1.57079633 {
            self.f_l[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f6 * 2.0) * falloff * v6;
        } else {
            self.f_l[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f6) * falloff * v6;
        }
        if f64::from(self.framenumber) * f7 < 1.57079633 {
            self.f_l[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f7 * 2.0) * falloff * v7;
        } else {
            self.f_l[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f7) * falloff * v7;
        }
        if f64::from(self.framenumber) * f8 < 1.57079633 {
            self.f_l[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f8 * 2.0) * falloff * v8;
        } else {
            self.f_l[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f8) * falloff * v8;
        }
        self.f_r[self.framenumber as usize] = 0.0;
        if f64::from(self.framenumber) * f1 < 1.57079633 {
            self.f_r[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f1 * 2.0) * falloff * v1;
        } else {
            self.f_r[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f1) * falloff * v1;
        }
        if f64::from(self.framenumber) * f2 < 1.57079633 {
            self.f_r[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f2 * 2.0) * falloff * v2;
        } else {
            self.f_r[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f2) * falloff * v2;
        }
        if f64::from(self.framenumber) * f3 < 1.57079633 {
            self.f_r[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f3 * 2.0) * falloff * v3;
        } else {
            self.f_r[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f3) * falloff * v3;
        }
        if f64::from(self.framenumber) * f4 < 1.57079633 {
            self.f_r[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f4 * 2.0) * falloff * v4;
        } else {
            self.f_r[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f4) * falloff * v4;
        }
        if f64::from(self.framenumber) * f5 < 1.57079633 {
            self.f_r[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f5 * 2.0) * falloff * v5;
        } else {
            self.f_r[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f5) * falloff * v5;
        }
        if f64::from(self.framenumber) * f6 < 1.57079633 {
            self.f_r[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f6 * 2.0) * falloff * v6;
        } else {
            self.f_r[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f6) * falloff * v6;
        }
        if f64::from(self.framenumber) * f7 < 1.57079633 {
            self.f_r[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f7 * 2.0) * falloff * v7;
        } else {
            self.f_r[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f7) * falloff * v7;
        }
        if f64::from(self.framenumber) * f8 < 1.57079633 {
            self.f_r[self.framenumber as usize] +=
                f64::sin(f64::from(self.framenumber) * f8 * 2.0) * falloff * v8;
        } else {
            self.f_r[self.framenumber as usize] +=
                f64::cos(f64::from(self.framenumber) * f8) * falloff * v8;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*left_sample, *right_sample);
            let [mut input_sample_l, mut input_sample_r] = dry;
            self.b_l[59] = self.b_l[58];
            self.b_l[58] = self.b_l[57];
            self.b_l[57] = self.b_l[56];
            self.b_l[56] = self.b_l[55];
            self.b_l[55] = self.b_l[54];
            self.b_l[54] = self.b_l[53];
            self.b_l[53] = self.b_l[52];
            self.b_l[52] = self.b_l[51];
            self.b_l[51] = self.b_l[50];
            self.b_l[50] = self.b_l[49];
            self.b_l[49] = self.b_l[48];
            self.b_l[48] = self.b_l[47];
            self.b_l[47] = self.b_l[46];
            self.b_l[46] = self.b_l[45];
            self.b_l[45] = self.b_l[44];
            self.b_l[44] = self.b_l[43];
            self.b_l[43] = self.b_l[42];
            self.b_l[42] = self.b_l[41];
            self.b_l[41] = self.b_l[40];
            self.b_l[40] = self.b_l[39];
            self.b_l[39] = self.b_l[38];
            self.b_l[38] = self.b_l[37];
            self.b_l[37] = self.b_l[36];
            self.b_l[36] = self.b_l[35];
            self.b_l[35] = self.b_l[34];
            self.b_l[34] = self.b_l[33];
            self.b_l[33] = self.b_l[32];
            self.b_l[32] = self.b_l[31];
            self.b_l[31] = self.b_l[30];
            self.b_l[30] = self.b_l[29];
            self.b_l[29] = self.b_l[28];
            self.b_l[28] = self.b_l[27];
            self.b_l[27] = self.b_l[26];
            self.b_l[26] = self.b_l[25];
            self.b_l[25] = self.b_l[24];
            self.b_l[24] = self.b_l[23];
            self.b_l[23] = self.b_l[22];
            self.b_l[22] = self.b_l[21];
            self.b_l[21] = self.b_l[20];
            self.b_l[20] = self.b_l[19];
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
            self.b_l[0] = input_sample_l;
            input_sample_l = self.b_l[1] * self.f_l[1];
            input_sample_l += self.b_l[2] * self.f_l[2];
            input_sample_l += self.b_l[3] * self.f_l[3];
            input_sample_l += self.b_l[4] * self.f_l[4];
            input_sample_l += self.b_l[5] * self.f_l[5];
            input_sample_l += self.b_l[6] * self.f_l[6];
            input_sample_l += self.b_l[7] * self.f_l[7];
            input_sample_l += self.b_l[8] * self.f_l[8];
            input_sample_l += self.b_l[9] * self.f_l[9];
            input_sample_l += self.b_l[10] * self.f_l[10];
            input_sample_l += self.b_l[11] * self.f_l[11];
            input_sample_l += self.b_l[12] * self.f_l[12];
            input_sample_l += self.b_l[13] * self.f_l[13];
            input_sample_l += self.b_l[14] * self.f_l[14];
            input_sample_l += self.b_l[15] * self.f_l[15];
            input_sample_l += self.b_l[16] * self.f_l[16];
            input_sample_l += self.b_l[17] * self.f_l[17];
            input_sample_l += self.b_l[18] * self.f_l[18];
            input_sample_l += self.b_l[19] * self.f_l[19];
            input_sample_l += self.b_l[20] * self.f_l[20];
            input_sample_l += self.b_l[21] * self.f_l[21];
            input_sample_l += self.b_l[22] * self.f_l[22];
            input_sample_l += self.b_l[23] * self.f_l[23];
            input_sample_l += self.b_l[24] * self.f_l[24];
            input_sample_l += self.b_l[25] * self.f_l[25];
            input_sample_l += self.b_l[26] * self.f_l[26];
            input_sample_l += self.b_l[27] * self.f_l[27];
            input_sample_l += self.b_l[28] * self.f_l[28];
            input_sample_l += self.b_l[29] * self.f_l[29];
            input_sample_l += self.b_l[30] * self.f_l[30];
            input_sample_l += self.b_l[31] * self.f_l[31];
            input_sample_l += self.b_l[32] * self.f_l[32];
            input_sample_l += self.b_l[33] * self.f_l[33];
            input_sample_l += self.b_l[34] * self.f_l[34];
            input_sample_l += self.b_l[35] * self.f_l[35];
            input_sample_l += self.b_l[36] * self.f_l[36];
            input_sample_l += self.b_l[37] * self.f_l[37];
            input_sample_l += self.b_l[38] * self.f_l[38];
            input_sample_l += self.b_l[39] * self.f_l[39];
            input_sample_l += self.b_l[40] * self.f_l[40];
            input_sample_l += self.b_l[41] * self.f_l[41];
            input_sample_l += self.b_l[42] * self.f_l[42];
            input_sample_l += self.b_l[43] * self.f_l[43];
            input_sample_l += self.b_l[44] * self.f_l[44];
            input_sample_l += self.b_l[45] * self.f_l[45];
            input_sample_l += self.b_l[46] * self.f_l[46];
            input_sample_l += self.b_l[47] * self.f_l[47];
            input_sample_l += self.b_l[48] * self.f_l[48];
            input_sample_l += self.b_l[49] * self.f_l[49];
            input_sample_l += self.b_l[50] * self.f_l[50];
            input_sample_l += self.b_l[51] * self.f_l[51];
            input_sample_l += self.b_l[52] * self.f_l[52];
            input_sample_l += self.b_l[53] * self.f_l[53];
            input_sample_l += self.b_l[54] * self.f_l[54];
            input_sample_l += self.b_l[55] * self.f_l[55];
            input_sample_l += self.b_l[56] * self.f_l[56];
            input_sample_l += self.b_l[57] * self.f_l[57];
            input_sample_l += self.b_l[58] * self.f_l[58];
            input_sample_l += self.b_l[59] * self.f_l[59];
            input_sample_l /= 12.0;
            self.b_r[59] = self.b_r[58];
            self.b_r[58] = self.b_r[57];
            self.b_r[57] = self.b_r[56];
            self.b_r[56] = self.b_r[55];
            self.b_r[55] = self.b_r[54];
            self.b_r[54] = self.b_r[53];
            self.b_r[53] = self.b_r[52];
            self.b_r[52] = self.b_r[51];
            self.b_r[51] = self.b_r[50];
            self.b_r[50] = self.b_r[49];
            self.b_r[49] = self.b_r[48];
            self.b_r[48] = self.b_r[47];
            self.b_r[47] = self.b_r[46];
            self.b_r[46] = self.b_r[45];
            self.b_r[45] = self.b_r[44];
            self.b_r[44] = self.b_r[43];
            self.b_r[43] = self.b_r[42];
            self.b_r[42] = self.b_r[41];
            self.b_r[41] = self.b_r[40];
            self.b_r[40] = self.b_r[39];
            self.b_r[39] = self.b_r[38];
            self.b_r[38] = self.b_r[37];
            self.b_r[37] = self.b_r[36];
            self.b_r[36] = self.b_r[35];
            self.b_r[35] = self.b_r[34];
            self.b_r[34] = self.b_r[33];
            self.b_r[33] = self.b_r[32];
            self.b_r[32] = self.b_r[31];
            self.b_r[31] = self.b_r[30];
            self.b_r[30] = self.b_r[29];
            self.b_r[29] = self.b_r[28];
            self.b_r[28] = self.b_r[27];
            self.b_r[27] = self.b_r[26];
            self.b_r[26] = self.b_r[25];
            self.b_r[25] = self.b_r[24];
            self.b_r[24] = self.b_r[23];
            self.b_r[23] = self.b_r[22];
            self.b_r[22] = self.b_r[21];
            self.b_r[21] = self.b_r[20];
            self.b_r[20] = self.b_r[19];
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
            self.b_r[0] = input_sample_r;
            input_sample_r = self.b_r[1] * self.f_r[1];
            input_sample_r += self.b_r[2] * self.f_r[2];
            input_sample_r += self.b_r[3] * self.f_r[3];
            input_sample_r += self.b_r[4] * self.f_r[4];
            input_sample_r += self.b_r[5] * self.f_r[5];
            input_sample_r += self.b_r[6] * self.f_r[6];
            input_sample_r += self.b_r[7] * self.f_r[7];
            input_sample_r += self.b_r[8] * self.f_r[8];
            input_sample_r += self.b_r[9] * self.f_r[9];
            input_sample_r += self.b_r[10] * self.f_r[10];
            input_sample_r += self.b_r[11] * self.f_r[11];
            input_sample_r += self.b_r[12] * self.f_r[12];
            input_sample_r += self.b_r[13] * self.f_r[13];
            input_sample_r += self.b_r[14] * self.f_r[14];
            input_sample_r += self.b_r[15] * self.f_r[15];
            input_sample_r += self.b_r[16] * self.f_r[16];
            input_sample_r += self.b_r[17] * self.f_r[17];
            input_sample_r += self.b_r[18] * self.f_r[18];
            input_sample_r += self.b_r[19] * self.f_r[19];
            input_sample_r += self.b_r[20] * self.f_r[20];
            input_sample_r += self.b_r[21] * self.f_r[21];
            input_sample_r += self.b_r[22] * self.f_r[22];
            input_sample_r += self.b_r[23] * self.f_r[23];
            input_sample_r += self.b_r[24] * self.f_r[24];
            input_sample_r += self.b_r[25] * self.f_r[25];
            input_sample_r += self.b_r[26] * self.f_r[26];
            input_sample_r += self.b_r[27] * self.f_r[27];
            input_sample_r += self.b_r[28] * self.f_r[28];
            input_sample_r += self.b_r[29] * self.f_r[29];
            input_sample_r += self.b_r[30] * self.f_r[30];
            input_sample_r += self.b_r[31] * self.f_r[31];
            input_sample_r += self.b_r[32] * self.f_r[32];
            input_sample_r += self.b_r[33] * self.f_r[33];
            input_sample_r += self.b_r[34] * self.f_r[34];
            input_sample_r += self.b_r[35] * self.f_r[35];
            input_sample_r += self.b_r[36] * self.f_r[36];
            input_sample_r += self.b_r[37] * self.f_r[37];
            input_sample_r += self.b_r[38] * self.f_r[38];
            input_sample_r += self.b_r[39] * self.f_r[39];
            input_sample_r += self.b_r[40] * self.f_r[40];
            input_sample_r += self.b_r[41] * self.f_r[41];
            input_sample_r += self.b_r[42] * self.f_r[42];
            input_sample_r += self.b_r[43] * self.f_r[43];
            input_sample_r += self.b_r[44] * self.f_r[44];
            input_sample_r += self.b_r[45] * self.f_r[45];
            input_sample_r += self.b_r[46] * self.f_r[46];
            input_sample_r += self.b_r[47] * self.f_r[47];
            input_sample_r += self.b_r[48] * self.f_r[48];
            input_sample_r += self.b_r[49] * self.f_r[49];
            input_sample_r += self.b_r[50] * self.f_r[50];
            input_sample_r += self.b_r[51] * self.f_r[51];
            input_sample_r += self.b_r[52] * self.f_r[52];
            input_sample_r += self.b_r[53] * self.f_r[53];
            input_sample_r += self.b_r[54] * self.f_r[54];
            input_sample_r += self.b_r[55] * self.f_r[55];
            input_sample_r += self.b_r[56] * self.f_r[56];
            input_sample_r += self.b_r[57] * self.f_r[57];
            input_sample_r += self.b_r[58] * self.f_r[58];
            input_sample_r += self.b_r[59] * self.f_r[59];
            input_sample_r /= 12.0;
            let mixed = math::mix(dry, [input_sample_l, input_sample_r], wet);
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
