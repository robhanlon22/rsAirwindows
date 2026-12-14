//! VoiceOfTheStarship · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "VoiceOfTheStarship",
    "rsvots",
    &[
        Parameter::new("Filter", 0.5),
        Parameter::new("Algrthm", 0.0).curve(|x| (x * 16.9).floor()),
    ],
);

#[derive(Debug)]
struct State {
    noise_al: f64,
    noise_bl: f64,
    noise_cl: f64,
    noise_ar: f64,
    noise_br: f64,
    noise_cr: f64,
    position: i32,
    quadratic: i32,
    flip_l: bool,
    flip_r: bool,
    filterflip: bool,
    b_l: [f64; 11],
    b_r: [f64; 11],
    f: [f64; 11],
    last_algorithm: i32,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise_al: 0.0,
            noise_bl: 0.0,
            noise_cl: 0.0,
            noise_ar: 0.0,
            noise_br: 0.0,
            noise_cr: 0.0,
            position: 99999999,
            quadratic: 0,
            flip_l: false,
            flip_r: false,
            filterflip: false,
            b_l: [0.0; 11],
            b_r: [0.0; 11],
            f: [0.0; 11],
            last_algorithm: 0,
            noise: crate::noise::Stereo::default(),
        }
    }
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
        let &[control_filter, control_algrthm] = params;
        let mut cutoff = f64::powf(f64::from(control_filter) * 0.89 + 0.1, 3.0);
        if cutoff > 1.0 {
            cutoff = 1.0;
        }
        let invcutoff: f64 = 1.0 - cutoff;
        let mut overallscale: f64 = (1.0 - f64::from(control_filter)) * 9.0 + 1.0;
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
        let mut lowcut: i32 = f64::floor(f64::from(control_algrthm) * 16.9) as i32;
        if self.last_algorithm != lowcut {
            self.noise_al = 0.0;
            self.noise_bl = 0.0;
            self.noise_cl = 0.0;
            self.noise_ar = 0.0;
            self.noise_br = 0.0;
            self.noise_cr = 0.0;
            for count in 0i32..11 {
                self.b_l[count as usize] = 0.0;
                self.b_r[count as usize] = 0.0;
            }
            self.last_algorithm = lowcut;
        }
        let mut dcut: i32 = 0;
        if lowcut > 15 {
            lowcut = 1151;
            dcut = 11517;
        }
        if lowcut == 15 {
            lowcut = 113;
            dcut = 1151;
        }
        if lowcut == 14 {
            lowcut = 71;
            dcut = 719;
        }
        if lowcut == 13 {
            lowcut = 53;
            dcut = 541;
        }
        if lowcut == 12 {
            lowcut = 31;
            dcut = 311;
        }
        if lowcut == 11 {
            lowcut = 23;
            dcut = 233;
        }
        if lowcut == 10 {
            lowcut = 19;
            dcut = 191;
        }
        if lowcut == 9 {
            lowcut = 17;
            dcut = 173;
        }
        if lowcut == 8 {
            lowcut = 13;
            dcut = 131;
        }
        if lowcut == 7 {
            lowcut = 11;
            dcut = 113;
        }
        if lowcut == 6 {
            lowcut = 7;
            dcut = 79;
        }
        if lowcut == 5 {
            lowcut = 6;
            dcut = 67;
        }
        if lowcut == 4 {
            lowcut = 5;
            dcut = 59;
        }
        if lowcut == 3 {
            lowcut = 4;
            dcut = 43;
        }
        if lowcut == 2 {
            lowcut = 3;
            dcut = 37;
        }
        if lowcut == 1 {
            lowcut = 2;
            dcut = 23;
        }
        if lowcut < 1 {
            lowcut = 1;
            dcut = 11;
        }
        let rumbletrim = f64::sqrt(f64::from(lowcut));
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            self.quadratic = i32::wrapping_sub(self.quadratic, 1);
            if self.quadratic < 0 {
                self.position = i32::wrapping_add(self.position, 1);
                self.quadratic = i32::wrapping_mul(self.position, self.position);
                self.quadratic %= 170003;
                self.quadratic = i32::wrapping_mul(self.quadratic, self.quadratic);
                self.quadratic %= 17011;
                self.quadratic = i32::wrapping_mul(self.quadratic, self.quadratic);
                self.quadratic %= 1709;
                self.quadratic = i32::wrapping_mul(self.quadratic, self.quadratic);
                self.quadratic %= dcut;
                self.quadratic = i32::wrapping_mul(self.quadratic, self.quadratic);
                self.quadratic %= lowcut;
                self.flip_l = self.noise_al < 0.0;
                self.flip_r = self.noise_ar < 0.0;
            }
            if self.flip_l {
                self.noise_al += f64::from(self.noise.left) / crate::noise::UINT_MAX;
            } else {
                self.noise_al -= f64::from(self.noise.left) / crate::noise::UINT_MAX;
            }
            if self.flip_r {
                self.noise_ar += f64::from(self.noise.right) / crate::noise::UINT_MAX;
            } else {
                self.noise_ar -= f64::from(self.noise.right) / crate::noise::UINT_MAX;
            }
            if self.filterflip {
                self.noise_bl *= invcutoff;
                self.noise_bl += self.noise_al * cutoff;
                input_sample_l = self.noise_bl;
                self.noise_br *= invcutoff;
                self.noise_br += self.noise_ar * cutoff;
                input_sample_r = self.noise_br;
            } else {
                self.noise_cl *= invcutoff;
                self.noise_cl += self.noise_al * cutoff;
                input_sample_l = self.noise_cl;
                self.noise_cr *= invcutoff;
                self.noise_cr += self.noise_ar * cutoff;
                input_sample_r = self.noise_cr;
            }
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
            input_sample_l *= self.f[0];
            input_sample_l += self.b_l[1] * self.f[1];
            input_sample_l += self.b_l[2] * self.f[2];
            input_sample_l += self.b_l[3] * self.f[3];
            input_sample_l += self.b_l[4] * self.f[4];
            input_sample_l += self.b_l[5] * self.f[5];
            input_sample_l += self.b_l[6] * self.f[6];
            input_sample_l += self.b_l[7] * self.f[7];
            input_sample_l += self.b_l[8] * self.f[8];
            input_sample_l += self.b_l[9] * self.f[9];
            input_sample_r *= self.f[0];
            input_sample_r += self.b_r[1] * self.f[1];
            input_sample_r += self.b_r[2] * self.f[2];
            input_sample_r += self.b_r[3] * self.f[3];
            input_sample_r += self.b_r[4] * self.f[4];
            input_sample_r += self.b_r[5] * self.f[5];
            input_sample_r += self.b_r[6] * self.f[6];
            input_sample_r += self.b_r[7] * self.f[7];
            input_sample_r += self.b_r[8] * self.f[8];
            input_sample_r += self.b_r[9] * self.f[9];
            input_sample_l *= 0.1;
            input_sample_r *= 0.1;
            input_sample_l *= invcutoff;
            input_sample_r *= invcutoff;
            input_sample_l /= rumbletrim;
            input_sample_r /= rumbletrim;
            self.flip_l = !self.flip_l;
            self.flip_r = !self.flip_r;
            self.filterflip = !self.filterflip;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
