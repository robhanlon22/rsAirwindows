//! UnBox · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "UnBox",
    "rsunbx",
    &[
        Parameter::new("Input", 0.5).linear(0.0, 2.0),
        Parameter::new("UnBox", 0.0),
        Parameter::new("Output", 0.5).linear(0.0, 2.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    a_l: [f64; 5],
    b_l: [f64; 5],
    c_l: [f64; 11],
    a_r: [f64; 5],
    b_r: [f64; 5],
    c_r: [f64; 11],
    e: [f64; 5],
    f: [f64; 11],
    iir_sample_al: f64,
    iir_sample_bl: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input, control_un_box, control_output] = params;
        let overallscale = crate::math::scale(sample_rate);
        let input = f64::from(control_input) * 2.0;
        let mut unbox = f64::from(control_un_box) + 1.0;
        unbox *= unbox;
        let iir_amount: f64 = unbox * 0.00052 / overallscale;
        let output = f64::from(control_output) * 2.0;
        let mut treble: f64 = unbox;
        let mut gain: f64 = treble;
        if gain > 1.0 {
            self.e[0] = 1.0;
            gain -= 1.0;
        } else {
            self.e[0] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.e[1] = 1.0;
            gain -= 1.0;
        } else {
            self.e[1] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.e[2] = 1.0;
            gain -= 1.0;
        } else {
            self.e[2] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.e[3] = 1.0;
            gain -= 1.0;
        } else {
            self.e[3] = gain;
            gain = 0.0;
        }
        if gain > 1.0 {
            self.e[4] = 1.0;
        } else {
            self.e[4] = gain;
        }
        if treble < 1.0 {
            treble = 1.0;
        }
        self.e[0] /= treble;
        self.e[1] /= treble;
        self.e[2] /= treble;
        self.e[3] /= treble;
        self.e[4] /= treble;
        treble = unbox * 2.0;
        gain = treble;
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
        if treble < 1.0 {
            treble = 1.0;
        }
        self.f[0] /= treble;
        self.f[1] /= treble;
        self.f[2] /= treble;
        self.f[3] /= treble;
        self.f[4] /= treble;
        self.f[5] /= treble;
        self.f[6] /= treble;
        self.f[7] /= treble;
        self.f[8] /= treble;
        self.f[9] /= treble;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = *left_sample;
            let mut input_sample_r: f64 = *right_sample;
            if input != 1.0 {
                input_sample_l *= input;
                input_sample_r *= input;
            }
            input_sample_l = crate::noise::denormal(input_sample_l, self.noise.left);
            input_sample_r = crate::noise::denormal(input_sample_r, self.noise.right);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.a_l[4] = self.a_l[3];
            self.a_l[3] = self.a_l[2];
            self.a_l[2] = self.a_l[1];
            self.a_l[1] = self.a_l[0];
            self.a_l[0] = input_sample_l;
            input_sample_l *= self.e[0];
            input_sample_l += self.a_l[1] * self.e[1];
            input_sample_l += self.a_l[2] * self.e[2];
            input_sample_l += self.a_l[3] * self.e[3];
            input_sample_l += self.a_l[4] * self.e[4];
            self.a_r[4] = self.a_r[3];
            self.a_r[3] = self.a_r[2];
            self.a_r[2] = self.a_r[1];
            self.a_r[1] = self.a_r[0];
            self.a_r[0] = input_sample_r;
            input_sample_r *= self.e[0];
            input_sample_r += self.a_r[1] * self.e[1];
            input_sample_r += self.a_r[2] * self.e[2];
            input_sample_r += self.a_r[3] * self.e[3];
            input_sample_r += self.a_r[4] * self.e[4];
            self.b_l[4] = self.b_l[3];
            self.b_l[3] = self.b_l[2];
            self.b_l[2] = self.b_l[1];
            self.b_l[1] = self.b_l[0];
            self.b_l[0] = input_sample_l;
            input_sample_l *= self.e[0];
            input_sample_l += self.b_l[1] * self.e[1];
            input_sample_l += self.b_l[2] * self.e[2];
            input_sample_l += self.b_l[3] * self.e[3];
            input_sample_l += self.b_l[4] * self.e[4];
            self.b_r[4] = self.b_r[3];
            self.b_r[3] = self.b_r[2];
            self.b_r[2] = self.b_r[1];
            self.b_r[1] = self.b_r[0];
            self.b_r[0] = input_sample_r;
            input_sample_r *= self.e[0];
            input_sample_r += self.b_r[1] * self.e[1];
            input_sample_r += self.b_r[2] * self.e[2];
            input_sample_r += self.b_r[3] * self.e[3];
            input_sample_r += self.b_r[4] * self.e[4];
            input_sample_l *= unbox;
            input_sample_r *= unbox;
            input_sample_l = input_sample_l.clamp(-1.2533141373155, 1.2533141373155);
            input_sample_l = f64::sin(input_sample_l * f64::abs(input_sample_l))
                / (if f64::abs(input_sample_l) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_l)
                });
            input_sample_r = input_sample_r.clamp(-1.2533141373155, 1.2533141373155);
            input_sample_r = f64::sin(input_sample_r * f64::abs(input_sample_r))
                / (if f64::abs(input_sample_r) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_r)
                });
            input_sample_l /= unbox;
            input_sample_r /= unbox;
            let mut accumulator_sample_l: f64 = dry_sample_l - input_sample_l;
            self.c_l[9] = self.c_l[8];
            self.c_l[8] = self.c_l[7];
            self.c_l[7] = self.c_l[6];
            self.c_l[6] = self.c_l[5];
            self.c_l[5] = self.c_l[4];
            self.c_l[4] = self.c_l[3];
            self.c_l[3] = self.c_l[2];
            self.c_l[2] = self.c_l[1];
            self.c_l[1] = self.c_l[0];
            self.c_l[0] = accumulator_sample_l;
            accumulator_sample_l *= self.f[0];
            accumulator_sample_l += self.c_l[1] * self.f[1];
            accumulator_sample_l += self.c_l[2] * self.f[2];
            accumulator_sample_l += self.c_l[3] * self.f[3];
            accumulator_sample_l += self.c_l[4] * self.f[4];
            accumulator_sample_l += self.c_l[5] * self.f[5];
            accumulator_sample_l += self.c_l[6] * self.f[6];
            accumulator_sample_l += self.c_l[7] * self.f[7];
            accumulator_sample_l += self.c_l[8] * self.f[8];
            accumulator_sample_l += self.c_l[9] * self.f[9];
            let mut accumulator_sample_r: f64 = dry_sample_r - input_sample_r;
            self.c_r[9] = self.c_r[8];
            self.c_r[8] = self.c_r[7];
            self.c_r[7] = self.c_r[6];
            self.c_r[6] = self.c_r[5];
            self.c_r[5] = self.c_r[4];
            self.c_r[4] = self.c_r[3];
            self.c_r[3] = self.c_r[2];
            self.c_r[2] = self.c_r[1];
            self.c_r[1] = self.c_r[0];
            self.c_r[0] = accumulator_sample_r;
            accumulator_sample_r *= self.f[0];
            accumulator_sample_r += self.c_r[1] * self.f[1];
            accumulator_sample_r += self.c_r[2] * self.f[2];
            accumulator_sample_r += self.c_r[3] * self.f[3];
            accumulator_sample_r += self.c_r[4] * self.f[4];
            accumulator_sample_r += self.c_r[5] * self.f[5];
            accumulator_sample_r += self.c_r[6] * self.f[6];
            accumulator_sample_r += self.c_r[7] * self.f[7];
            accumulator_sample_r += self.c_r[8] * self.f[8];
            accumulator_sample_r += self.c_r[9] * self.f[9];
            self.iir_sample_al =
                self.iir_sample_al * (1.0 - iir_amount) + accumulator_sample_l * iir_amount;
            accumulator_sample_l -= self.iir_sample_al;
            self.iir_sample_ar =
                self.iir_sample_ar * (1.0 - iir_amount) + accumulator_sample_r * iir_amount;
            accumulator_sample_r -= self.iir_sample_ar;
            self.iir_sample_bl =
                self.iir_sample_bl * (1.0 - iir_amount) + accumulator_sample_l * iir_amount;
            accumulator_sample_l -= self.iir_sample_bl;
            self.iir_sample_br =
                self.iir_sample_br * (1.0 - iir_amount) + accumulator_sample_r * iir_amount;
            accumulator_sample_r -= self.iir_sample_br;
            input_sample_l = dry_sample_l - accumulator_sample_l;
            input_sample_r = dry_sample_r - accumulator_sample_r;
            if output != 1.0 {
                input_sample_l *= output;
                input_sample_r *= output;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
