//! BuildATPDF · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BuildATPDF",
    "rsbltp",
    &[
        Parameter::new("First", 0.5).linear(-1.0, 1.0),
        Parameter::new("Second", 0.5).linear(-1.0, 1.0),
        Parameter::new("Third", 0.5).linear(-1.0, 1.0),
        Parameter::new("Fourth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Fifth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Sixth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Seventh", 0.5).linear(-1.0, 1.0),
        Parameter::new("Eighth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Ninth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tenth", 0.5).linear(-1.0, 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    b_l: [f64; 11],
    b_r: [f64; 11],
    f: [f64; 11],
    noise: crate::noise::Stereo,
}

impl Kernel<10> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_first, control_second, control_third, control_fourth, control_fifth, control_sixth, control_seventh, control_eighth, control_ninth, control_tenth] =
            params;
        self.f[0] = f64::from(control_first * 2.0f32 - 1.0f32);
        self.f[1] = f64::from(control_second * 2.0f32 - 1.0f32);
        self.f[2] = f64::from(control_third * 2.0f32 - 1.0f32);
        self.f[3] = f64::from(control_fourth * 2.0f32 - 1.0f32);
        self.f[4] = f64::from(control_fifth * 2.0f32 - 1.0f32);
        self.f[5] = f64::from(control_sixth * 2.0f32 - 1.0f32);
        self.f[6] = f64::from(control_seventh * 2.0f32 - 1.0f32);
        self.f[7] = f64::from(control_eighth * 2.0f32 - 1.0f32);
        self.f[8] = f64::from(control_ninth * 2.0f32 - 1.0f32);
        self.f[9] = f64::from(control_tenth * 2.0f32 - 1.0f32);
        let mut current_dither: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            input_sample_l *= 8388608.0;
            input_sample_r *= 8388608.0;
            self.b_l[9] = self.b_l[8];
            self.b_l[8] = self.b_l[7];
            self.b_l[7] = self.b_l[6];
            self.b_l[6] = self.b_l[5];
            self.b_l[5] = self.b_l[4];
            self.b_l[4] = self.b_l[3];
            self.b_l[3] = self.b_l[2];
            self.b_l[2] = self.b_l[1];
            self.b_l[1] = self.b_l[0];
            self.b_l[0] = f64::from(self.noise.left) / crate::noise::UINT_MAX;
            current_dither = self.b_l[0] * self.f[0];
            current_dither += self.b_l[1] * self.f[1];
            current_dither += self.b_l[2] * self.f[2];
            current_dither += self.b_l[3] * self.f[3];
            current_dither += self.b_l[4] * self.f[4];
            current_dither += self.b_l[5] * self.f[5];
            current_dither += self.b_l[6] * self.f[6];
            current_dither += self.b_l[7] * self.f[7];
            current_dither += self.b_l[8] * self.f[8];
            current_dither += self.b_l[9] * self.f[9];
            input_sample_l += current_dither;
            self.b_r[9] = self.b_r[8];
            self.b_r[8] = self.b_r[7];
            self.b_r[7] = self.b_r[6];
            self.b_r[6] = self.b_r[5];
            self.b_r[5] = self.b_r[4];
            self.b_r[4] = self.b_r[3];
            self.b_r[3] = self.b_r[2];
            self.b_r[2] = self.b_r[1];
            self.b_r[1] = self.b_r[0];
            self.b_r[0] = f64::from(self.noise.right) / crate::noise::UINT_MAX;
            current_dither = self.b_r[0] * self.f[0];
            current_dither += self.b_r[1] * self.f[1];
            current_dither += self.b_r[2] * self.f[2];
            current_dither += self.b_r[3] * self.f[3];
            current_dither += self.b_r[4] * self.f[4];
            current_dither += self.b_r[5] * self.f[5];
            current_dither += self.b_r[6] * self.f[6];
            current_dither += self.b_r[7] * self.f[7];
            current_dither += self.b_r[8] * self.f[8];
            current_dither += self.b_r[9] * self.f[9];
            input_sample_r += current_dither;
            input_sample_l = f64::floor(input_sample_l);
            input_sample_r = f64::floor(input_sample_r);
            input_sample_l /= 8388608.0;
            input_sample_r /= 8388608.0;
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
