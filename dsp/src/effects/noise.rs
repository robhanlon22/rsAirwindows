//! Noise · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Noise",
    "rsnois",
    &[
        Parameter::new("HighCut", 0.5),
        Parameter::new("LowCut", 0.5),
        Parameter::new("LShape", 0.5),
        Parameter::new("Decay", 1.0),
        Parameter::new("Distnc", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise_al: f64,
    noise_bl: f64,
    noise_cl: f64,
    rumble_al: f64,
    rumble_bl: f64,
    surge_l: f64,
    noise_ar: f64,
    noise_br: f64,
    noise_cr: f64,
    rumble_ar: f64,
    rumble_br: f64,
    surge_r: f64,
    position: i32,
    quadratic: i32,
    flip_l: bool,
    flip_r: bool,
    filterflip: bool,
    b_l: [f64; 11],
    b_r: [f64; 11],
    f: [f64; 11],
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise_al: 0.0,
            noise_bl: 0.0,
            noise_cl: 0.0,
            rumble_al: 0.0,
            rumble_bl: 0.0,
            surge_l: 0.0,
            noise_ar: 0.0,
            noise_br: 0.0,
            noise_cr: 0.0,
            rumble_ar: 0.0,
            rumble_br: 0.0,
            surge_r: 0.0,
            position: 99999999,
            quadratic: 0,
            flip_l: false,
            flip_r: false,
            filterflip: false,
            b_l: [0.0; 11],
            b_r: [0.0; 11],
            f: [0.0; 11],
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_high_cut, control_low_cut, control_l_shape, control_decay, control_distnc, control_dry_wet] =
            params;
        let mut cutoff_l: f64;
        let mut cutoff_r: f64;
        let cutofftarget = f64::from(control_high_cut) * 3.5;
        let rumblecutoff: f64 = cutofftarget * 0.005;
        let mut invcutoff_l: f64;
        let mut invcutoff_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut highpass = f64::from(control_l_shape) * 38.0;
        let mut lowcut: i32 = f64::floor(highpass) as i32;
        let mut dcut: i32 = 0;
        if lowcut > 37 {
            dcut = 1151;
        }
        if lowcut == 37 {
            dcut = 1091;
        }
        if lowcut == 36 {
            dcut = 1087;
        }
        if lowcut == 35 {
            dcut = 1031;
        }
        if lowcut == 34 {
            dcut = 1013;
        }
        if lowcut == 33 {
            dcut = 971;
        }
        if lowcut == 32 {
            dcut = 907;
        }
        if lowcut == 31 {
            dcut = 839;
        }
        if lowcut == 30 {
            dcut = 797;
        }
        if lowcut == 29 {
            dcut = 733;
        }
        if lowcut == 28 {
            dcut = 719;
        }
        if lowcut == 27 {
            dcut = 673;
        }
        if lowcut == 26 {
            dcut = 613;
        }
        if lowcut == 25 {
            dcut = 593;
        }
        if lowcut == 24 {
            dcut = 541;
        }
        if lowcut == 23 {
            dcut = 479;
        }
        if lowcut == 22 {
            dcut = 431;
        }
        if lowcut == 21 {
            dcut = 419;
        }
        if lowcut == 20 {
            dcut = 373;
        }
        if lowcut == 19 {
            dcut = 311;
        }
        if lowcut == 18 {
            dcut = 293;
        }
        if lowcut == 17 {
            dcut = 233;
        }
        if lowcut == 16 {
            dcut = 191;
        }
        if lowcut == 15 {
            dcut = 173;
        }
        if lowcut == 14 {
            dcut = 131;
        }
        if lowcut == 13 {
            dcut = 113;
        }
        if lowcut == 12 {
            dcut = 71;
        }
        if lowcut == 11 {
            dcut = 53;
        }
        if lowcut == 10 {
            dcut = 31;
        }
        if lowcut == 9 {
            dcut = 27;
        }
        if lowcut == 8 {
            dcut = 23;
        }
        if lowcut == 7 {
            dcut = 19;
        }
        if lowcut == 6 {
            dcut = 17;
        }
        if lowcut == 5 {
            dcut = 13;
        }
        if lowcut == 4 {
            dcut = 11;
        }
        if lowcut == 3 {
            dcut = 7;
        }
        if lowcut == 2 {
            dcut = 5;
        }
        if lowcut < 2 {
            dcut = 3;
        }
        highpass = f64::from(control_low_cut) * 22.0;
        lowcut = (f64::floor(highpass) + 1.0) as i32;
        let mut decay: f64 = 0.001 - (1.0 - f64::powf(1.0 - f64::from(control_decay), 3.0)) * 0.001;
        if decay == 0.001 {
            decay = 0.1;
        }
        let mut wet = f64::from(control_dry_wet);
        wet *= 0.01;
        let mut correction_sample: f64;
        let mut accumulator_sample_l: f64;
        let mut accumulator_sample_r: f64;
        let mut overallscale = f64::from(control_distnc) * 9.0 + 1.0;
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
            if self.surge_l < f64::abs(input_sample_l) {
                self.surge_l += f64::from(self.noise.left) / crate::noise::UINT_MAX
                    * (f64::abs(input_sample_l) - self.surge_l);
                if self.surge_l > 1.0 {
                    self.surge_l = 1.0;
                }
            } else {
                self.surge_l -= f64::from(self.noise.left) / crate::noise::UINT_MAX
                    * (self.surge_l - f64::abs(input_sample_l))
                    * decay;
                if self.surge_l < 0.0 {
                    self.surge_l = 0.0;
                }
            }
            cutoff_l = f64::powf(cutofftarget * self.surge_l, 5.0);
            if cutoff_l > 1.0 {
                cutoff_l = 1.0;
            }
            invcutoff_l = 1.0 - cutoff_l;
            if self.surge_r < f64::abs(input_sample_r) {
                self.surge_r += f64::from(self.noise.right) / crate::noise::UINT_MAX
                    * (f64::abs(input_sample_r) - self.surge_r);
                if self.surge_r > 1.0 {
                    self.surge_r = 1.0;
                }
            } else {
                self.surge_r -= f64::from(self.noise.right) / crate::noise::UINT_MAX
                    * (self.surge_r - f64::abs(input_sample_r))
                    * decay;
                if self.surge_r < 0.0 {
                    self.surge_r = 0.0;
                }
            }
            cutoff_r = f64::powf(cutofftarget * self.surge_r, 5.0);
            if cutoff_r > 1.0 {
                cutoff_r = 1.0;
            }
            invcutoff_r = 1.0 - cutoff_r;
            self.flip_l = !self.flip_l;
            self.flip_r = !self.flip_r;
            self.filterflip = !self.filterflip;
            self.quadratic = i32::wrapping_sub(self.quadratic, 1);
            if self.quadratic < 0 {
                self.position = i32::wrapping_add(self.position, 1);
                self.quadratic = i32::wrapping_mul(self.position, self.position);
                self.quadratic %= 170003;
                self.quadratic = i32::wrapping_mul(self.quadratic, self.quadratic);
                self.quadratic %= 17011;
                self.quadratic = i32::wrapping_mul(self.quadratic, self.quadratic);
                self.quadratic %= dcut;
                self.quadratic = i32::wrapping_mul(self.quadratic, self.quadratic);
                self.quadratic %= lowcut;
                self.flip_l = self.noise_al < 0.0;
                self.flip_r = self.noise_ar < 0.0;
            }
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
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
                self.noise_bl *= invcutoff_l;
                self.noise_bl += self.noise_al * cutoff_l;
                input_sample_l = self.noise_bl + self.noise_cl;
                self.rumble_al *= 1.0 - rumblecutoff;
                self.rumble_al += input_sample_l * rumblecutoff;
                self.noise_br *= invcutoff_r;
                self.noise_br += self.noise_ar * cutoff_r;
                input_sample_r = self.noise_br + self.noise_cr;
                self.rumble_ar *= 1.0 - rumblecutoff;
                self.rumble_ar += input_sample_r * rumblecutoff;
            } else {
                self.noise_cl *= invcutoff_l;
                self.noise_cl += self.noise_al * cutoff_l;
                input_sample_l = self.noise_bl + self.noise_cl;
                self.rumble_bl *= 1.0 - rumblecutoff;
                self.rumble_bl += input_sample_l * rumblecutoff;
                self.noise_cr *= invcutoff_r;
                self.noise_cr += self.noise_ar * cutoff_r;
                input_sample_r = self.noise_br + self.noise_cr;
                self.rumble_br *= 1.0 - rumblecutoff;
                self.rumble_br += input_sample_r * rumblecutoff;
            }
            input_sample_l -= self.rumble_al + self.rumble_bl;
            input_sample_l *= 1.0 - rumblecutoff;
            input_sample_r -= self.rumble_ar + self.rumble_br;
            input_sample_r *= 1.0 - rumblecutoff;
            input_sample_l *= wet;
            input_sample_l += dry_sample_l * (1.0 - wet);
            input_sample_r *= wet;
            input_sample_r += dry_sample_r * (1.0 - wet);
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
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
