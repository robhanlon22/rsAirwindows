//! Tape · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Tape",
    "rstape",
    &[
        Parameter::new("Slam", 0.5)
            .curve(|x| (x - 0.5) * 24.0)
            .unit("dB"),
        Parameter::new("Bump", 0.5),
    ],
);

#[derive(Debug, Default)]
struct State {
    iir_mid_roller_al: f64,
    iir_mid_roller_bl: f64,
    iir_head_bump_al: f64,
    iir_head_bump_bl: f64,
    iir_mid_roller_ar: f64,
    iir_mid_roller_br: f64,
    iir_head_bump_ar: f64,
    iir_head_bump_br: f64,
    biquad_al: [f64; 9],
    biquad_bl: [f64; 9],
    biquad_cl: [f64; 9],
    biquad_dl: [f64; 9],
    biquad_ar: [f64; 9],
    biquad_br: [f64; 9],
    biquad_cr: [f64; 9],
    biquad_dr: [f64; 9],
    flip: bool,
    last_sample_l: f64,
    last_sample_r: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if precision.is_single() {
            return self.render_single(sample_rate, params, left, right);
        }
        let control_slam = params[0];
        let control_bump = params[1];
        let overallscale = crate::math::scale(sample_rate);
        let inputgain = f64::powf(10.0, (f64::from(control_slam) - 0.5) * 24.0 / 20.0);
        let bumpgain = f64::from(control_bump) * 0.1;
        let head_bump_freq: f64 = 0.12 / overallscale;
        let softness: f64 = 0.6180339887498949;
        let roll_amount: f64 = (1.0 - softness) / overallscale;
        self.biquad_al[0] = {
            self.biquad_bl[0] = {
                self.biquad_ar[0] = {
                    self.biquad_br[0] = 0.0072 / overallscale;
                    self.biquad_br[0]
                };
                self.biquad_ar[0]
            };
            self.biquad_bl[0]
        };
        self.biquad_al[1] = {
            self.biquad_bl[1] = {
                self.biquad_ar[1] = {
                    self.biquad_br[1] = 0.0009;
                    self.biquad_br[1]
                };
                self.biquad_ar[1]
            };
            self.biquad_bl[1]
        };
        let mut k = f64::tan(std::f64::consts::PI * self.biquad_br[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad_br[1] + k * k);
        self.biquad_al[2] = {
            self.biquad_bl[2] = {
                self.biquad_ar[2] = {
                    self.biquad_br[2] = k / self.biquad_br[1] * norm;
                    self.biquad_br[2]
                };
                self.biquad_ar[2]
            };
            self.biquad_bl[2]
        };
        self.biquad_al[4] = {
            self.biquad_bl[4] = {
                self.biquad_ar[4] = {
                    self.biquad_br[4] = -self.biquad_br[2];
                    self.biquad_br[4]
                };
                self.biquad_ar[4]
            };
            self.biquad_bl[4]
        };
        self.biquad_al[5] = {
            self.biquad_bl[5] = {
                self.biquad_ar[5] = {
                    self.biquad_br[5] = 2.0 * (k * k - 1.0) * norm;
                    self.biquad_br[5]
                };
                self.biquad_ar[5]
            };
            self.biquad_bl[5]
        };
        self.biquad_al[6] = {
            self.biquad_bl[6] = {
                self.biquad_ar[6] = {
                    self.biquad_br[6] = (1.0 - k / self.biquad_br[1] + k * k) * norm;
                    self.biquad_br[6]
                };
                self.biquad_ar[6]
            };
            self.biquad_bl[6]
        };
        self.biquad_cl[0] = {
            self.biquad_dl[0] = {
                self.biquad_cr[0] = {
                    self.biquad_dr[0] = 0.032 / overallscale;
                    self.biquad_dr[0]
                };
                self.biquad_cr[0]
            };
            self.biquad_dl[0]
        };
        self.biquad_cl[1] = {
            self.biquad_dl[1] = {
                self.biquad_cr[1] = {
                    self.biquad_dr[1] = 0.0007;
                    self.biquad_dr[1]
                };
                self.biquad_cr[1]
            };
            self.biquad_dl[1]
        };
        k = f64::tan(std::f64::consts::PI * self.biquad_dr[0]);
        norm = 1.0 / (1.0 + k / self.biquad_dr[1] + k * k);
        self.biquad_cl[2] = {
            self.biquad_dl[2] = {
                self.biquad_cr[2] = {
                    self.biquad_dr[2] = k / self.biquad_dr[1] * norm;
                    self.biquad_dr[2]
                };
                self.biquad_cr[2]
            };
            self.biquad_dl[2]
        };
        self.biquad_cl[4] = {
            self.biquad_dl[4] = {
                self.biquad_cr[4] = {
                    self.biquad_dr[4] = -self.biquad_dr[2];
                    self.biquad_dr[4]
                };
                self.biquad_cr[4]
            };
            self.biquad_dl[4]
        };
        self.biquad_cl[5] = {
            self.biquad_dl[5] = {
                self.biquad_cr[5] = {
                    self.biquad_dr[5] = 2.0 * (k * k - 1.0) * norm;
                    self.biquad_dr[5]
                };
                self.biquad_cr[5]
            };
            self.biquad_dl[5]
        };
        self.biquad_cl[6] = {
            self.biquad_dl[6] = {
                self.biquad_cr[6] = {
                    self.biquad_dr[6] = (1.0 - k / self.biquad_dr[1] + k * k) * norm;
                    self.biquad_dr[6]
                };
                self.biquad_cr[6]
            };
            self.biquad_dl[6]
        };
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if inputgain < 1.0 {
                input_sample_l *= inputgain;
                input_sample_r *= inputgain;
            }
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let highs_sample_l: f64;
            let highs_sample_r: f64;
            let mut temp_sample: f64;
            if self.flip {
                self.iir_mid_roller_al =
                    self.iir_mid_roller_al * (1.0 - roll_amount) + input_sample_l * roll_amount;
                self.iir_mid_roller_ar =
                    self.iir_mid_roller_ar * (1.0 - roll_amount) + input_sample_r * roll_amount;
                highs_sample_l = input_sample_l - self.iir_mid_roller_al;
                highs_sample_r = input_sample_r - self.iir_mid_roller_ar;
                self.iir_head_bump_al += input_sample_l * 0.05;
                self.iir_head_bump_ar += input_sample_r * 0.05;
                self.iir_head_bump_al -= self.iir_head_bump_al
                    * self.iir_head_bump_al
                    * self.iir_head_bump_al
                    * head_bump_freq;
                self.iir_head_bump_ar -= self.iir_head_bump_ar
                    * self.iir_head_bump_ar
                    * self.iir_head_bump_ar
                    * head_bump_freq;
                self.iir_head_bump_al = f64::sin(self.iir_head_bump_al);
                self.iir_head_bump_ar = f64::sin(self.iir_head_bump_ar);
                temp_sample = self.iir_head_bump_al * self.biquad_al[2] + self.biquad_al[7];
                self.biquad_al[7] = self.iir_head_bump_al * self.biquad_al[3]
                    - temp_sample * self.biquad_al[5]
                    + self.biquad_al[8];
                self.biquad_al[8] =
                    self.iir_head_bump_al * self.biquad_al[4] - temp_sample * self.biquad_al[6];
                self.iir_head_bump_al = temp_sample;
                self.iir_head_bump_al = self.iir_head_bump_al.clamp(-1.0, 1.0);
                self.iir_head_bump_al = f64::asin(self.iir_head_bump_al);
                temp_sample = self.iir_head_bump_ar * self.biquad_ar[2] + self.biquad_ar[7];
                self.biquad_ar[7] = self.iir_head_bump_ar * self.biquad_ar[3]
                    - temp_sample * self.biquad_ar[5]
                    + self.biquad_ar[8];
                self.biquad_ar[8] =
                    self.iir_head_bump_ar * self.biquad_ar[4] - temp_sample * self.biquad_ar[6];
                self.iir_head_bump_ar = temp_sample;
                self.iir_head_bump_ar = self.iir_head_bump_ar.clamp(-1.0, 1.0);
                self.iir_head_bump_ar = f64::asin(self.iir_head_bump_ar);
                input_sample_l = f64::sin(input_sample_l);
                temp_sample = input_sample_l * self.biquad_cl[2] + self.biquad_cl[7];
                self.biquad_cl[7] = input_sample_l * self.biquad_cl[3]
                    - temp_sample * self.biquad_cl[5]
                    + self.biquad_cl[8];
                self.biquad_cl[8] =
                    input_sample_l * self.biquad_cl[4] - temp_sample * self.biquad_cl[6];
                input_sample_l = temp_sample;
                input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                input_sample_l = f64::asin(input_sample_l);
                input_sample_r = f64::sin(input_sample_r);
                temp_sample = input_sample_r * self.biquad_cr[2] + self.biquad_cr[7];
                self.biquad_cr[7] = input_sample_r * self.biquad_cr[3]
                    - temp_sample * self.biquad_cr[5]
                    + self.biquad_cr[8];
                self.biquad_cr[8] =
                    input_sample_r * self.biquad_cr[4] - temp_sample * self.biquad_cr[6];
                input_sample_r = temp_sample;
                input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                input_sample_r = f64::asin(input_sample_r);
            } else {
                self.iir_mid_roller_bl =
                    self.iir_mid_roller_bl * (1.0 - roll_amount) + input_sample_l * roll_amount;
                self.iir_mid_roller_br =
                    self.iir_mid_roller_br * (1.0 - roll_amount) + input_sample_r * roll_amount;
                highs_sample_l = input_sample_l - self.iir_mid_roller_bl;
                highs_sample_r = input_sample_r - self.iir_mid_roller_br;
                self.iir_head_bump_bl += input_sample_l * 0.05;
                self.iir_head_bump_br += input_sample_r * 0.05;
                self.iir_head_bump_bl -= self.iir_head_bump_bl
                    * self.iir_head_bump_bl
                    * self.iir_head_bump_bl
                    * head_bump_freq;
                self.iir_head_bump_br -= self.iir_head_bump_br
                    * self.iir_head_bump_br
                    * self.iir_head_bump_br
                    * head_bump_freq;
                self.iir_head_bump_bl = f64::sin(self.iir_head_bump_bl);
                self.iir_head_bump_br = f64::sin(self.iir_head_bump_br);
                temp_sample = self.iir_head_bump_bl * self.biquad_bl[2] + self.biquad_bl[7];
                self.biquad_bl[7] = self.iir_head_bump_bl * self.biquad_bl[3]
                    - temp_sample * self.biquad_bl[5]
                    + self.biquad_bl[8];
                self.biquad_bl[8] =
                    self.iir_head_bump_bl * self.biquad_bl[4] - temp_sample * self.biquad_bl[6];
                self.iir_head_bump_bl = temp_sample;
                self.iir_head_bump_bl = self.iir_head_bump_bl.clamp(-1.0, 1.0);
                self.iir_head_bump_bl = f64::asin(self.iir_head_bump_bl);
                temp_sample = self.iir_head_bump_br * self.biquad_br[2] + self.biquad_br[7];
                self.biquad_br[7] = self.iir_head_bump_br * self.biquad_br[3]
                    - temp_sample * self.biquad_br[5]
                    + self.biquad_br[8];
                self.biquad_br[8] =
                    self.iir_head_bump_br * self.biquad_br[4] - temp_sample * self.biquad_br[6];
                self.iir_head_bump_br = temp_sample;
                self.iir_head_bump_br = self.iir_head_bump_br.clamp(-1.0, 1.0);
                self.iir_head_bump_br = f64::asin(self.iir_head_bump_br);
                input_sample_l = f64::sin(input_sample_l);
                temp_sample = input_sample_l * self.biquad_dl[2] + self.biquad_dl[7];
                self.biquad_dl[7] = input_sample_l * self.biquad_dl[3]
                    - temp_sample * self.biquad_dl[5]
                    + self.biquad_dl[8];
                self.biquad_dl[8] =
                    input_sample_l * self.biquad_dl[4] - temp_sample * self.biquad_dl[6];
                input_sample_l = temp_sample;
                input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                input_sample_l = f64::asin(input_sample_l);
                input_sample_r = f64::sin(input_sample_r);
                temp_sample = input_sample_r * self.biquad_dr[2] + self.biquad_dr[7];
                self.biquad_dr[7] = input_sample_r * self.biquad_dr[3]
                    - temp_sample * self.biquad_dr[5]
                    + self.biquad_dr[8];
                self.biquad_dr[8] =
                    input_sample_r * self.biquad_dr[4] - temp_sample * self.biquad_dr[6];
                input_sample_r = temp_sample;
                input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                input_sample_r = f64::asin(input_sample_r);
            }
            self.flip = !self.flip;
            let ground_sample_l: f64 = dry_sample_l - input_sample_l;
            let ground_sample_r: f64 = dry_sample_r - input_sample_r;
            if inputgain > 1.0 {
                input_sample_l *= inputgain;
                input_sample_r *= inputgain;
            }
            let mut apply_soften = f64::abs(highs_sample_l) * 1.57079633;
            if apply_soften > 1.57079633 {
                apply_soften = 1.57079633;
            }
            apply_soften = 1.0 - f64::cos(apply_soften);
            if highs_sample_l > 0.0 {
                input_sample_l -= apply_soften;
            }
            if highs_sample_l < 0.0 {
                input_sample_l += apply_soften;
            }
            apply_soften = f64::abs(highs_sample_r) * 1.57079633;
            if apply_soften > 1.57079633 {
                apply_soften = 1.57079633;
            }
            apply_soften = 1.0 - f64::cos(apply_soften);
            if highs_sample_r > 0.0 {
                input_sample_r -= apply_soften;
            }
            if highs_sample_r < 0.0 {
                input_sample_r += apply_soften;
            }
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
            let mut suppress: f64 = (1.0 - f64::abs(input_sample_l)) * 0.00013;
            if self.iir_head_bump_al > suppress {
                self.iir_head_bump_al -= suppress;
            }
            if self.iir_head_bump_al < -suppress {
                self.iir_head_bump_al += suppress;
            }
            if self.iir_head_bump_bl > suppress {
                self.iir_head_bump_bl -= suppress;
            }
            if self.iir_head_bump_bl < -suppress {
                self.iir_head_bump_bl += suppress;
            }
            suppress = (1.0 - f64::abs(input_sample_r)) * 0.00013;
            if self.iir_head_bump_ar > suppress {
                self.iir_head_bump_ar -= suppress;
            }
            if self.iir_head_bump_ar < -suppress {
                self.iir_head_bump_ar += suppress;
            }
            if self.iir_head_bump_br > suppress {
                self.iir_head_bump_br -= suppress;
            }
            if self.iir_head_bump_br < -suppress {
                self.iir_head_bump_br += suppress;
            }
            input_sample_l += ground_sample_l;
            input_sample_r += ground_sample_r;
            input_sample_l += (self.iir_head_bump_al + self.iir_head_bump_bl) * bumpgain;
            input_sample_r += (self.iir_head_bump_ar + self.iir_head_bump_br) * bumpgain;
            if self.last_sample_l >= 0.99 {
                if input_sample_l < 0.99 {
                    self.last_sample_l = 0.99 * softness + input_sample_l * (1.0 - softness);
                } else {
                    self.last_sample_l = 0.99;
                }
            }
            if self.last_sample_l <= -0.99 {
                if input_sample_l > -0.99 {
                    self.last_sample_l = -0.99 * softness + input_sample_l * (1.0 - softness);
                } else {
                    self.last_sample_l = -0.99;
                }
            }
            if input_sample_l > 0.99 {
                if self.last_sample_l < 0.99 {
                    input_sample_l = 0.99 * softness + self.last_sample_l * (1.0 - softness);
                } else {
                    input_sample_l = 0.99;
                }
            }
            if input_sample_l < -0.99 {
                if self.last_sample_l > -0.99 {
                    input_sample_l = -0.99 * softness + self.last_sample_l * (1.0 - softness);
                } else {
                    input_sample_l = -0.99;
                }
            }
            self.last_sample_l = input_sample_l;
            if self.last_sample_r >= 0.99 {
                if input_sample_r < 0.99 {
                    self.last_sample_r = 0.99 * softness + input_sample_r * (1.0 - softness);
                } else {
                    self.last_sample_r = 0.99;
                }
            }
            if self.last_sample_r <= -0.99 {
                if input_sample_r > -0.99 {
                    self.last_sample_r = -0.99 * softness + input_sample_r * (1.0 - softness);
                } else {
                    self.last_sample_r = -0.99;
                }
            }
            if input_sample_r > 0.99 {
                if self.last_sample_r < 0.99 {
                    input_sample_r = 0.99 * softness + self.last_sample_r * (1.0 - softness);
                } else {
                    input_sample_r = 0.99;
                }
            }
            if input_sample_r < -0.99 {
                if self.last_sample_r > -0.99 {
                    input_sample_r = -0.99 * softness + self.last_sample_r * (1.0 - softness);
                } else {
                    input_sample_r = -0.99;
                }
            }
            self.last_sample_r = input_sample_r;
            input_sample_l = input_sample_l.clamp(-0.99, 0.99);
            input_sample_r = input_sample_r.clamp(-0.99, 0.99);
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
// This processor has distinct arithmetic in the original float path.
impl State {
    fn render_single(
        &mut self,
        sample_rate: f64,
        params: &[f32],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let control_slam = params[0];
        let control_bump = params[1];
        let overallscale = crate::math::scale(sample_rate);
        let inputgain = f64::powf(10.0, (f64::from(control_slam) - 0.5) * 24.0 / 20.0);
        let bumpgain = f64::from(control_bump) * 0.1;
        let head_bump_freq: f64 = 0.12 / overallscale;
        let softness: f64 = 0.6180339887498949;
        let roll_amount: f64 = (1.0 - softness) / overallscale;
        self.biquad_al[0] = {
            self.biquad_bl[0] = {
                self.biquad_ar[0] = {
                    self.biquad_br[0] = 0.0072 / overallscale;
                    self.biquad_br[0]
                };
                self.biquad_ar[0]
            };
            self.biquad_bl[0]
        };
        self.biquad_al[1] = {
            self.biquad_bl[1] = {
                self.biquad_ar[1] = {
                    self.biquad_br[1] = 0.0009;
                    self.biquad_br[1]
                };
                self.biquad_ar[1]
            };
            self.biquad_bl[1]
        };
        let mut k = f64::tan(std::f64::consts::PI * self.biquad_br[0]);
        let mut norm: f64 = 1.0 / (1.0 + k / self.biquad_br[1] + k * k);
        self.biquad_al[2] = {
            self.biquad_bl[2] = {
                self.biquad_ar[2] = {
                    self.biquad_br[2] = k / self.biquad_br[1] * norm;
                    self.biquad_br[2]
                };
                self.biquad_ar[2]
            };
            self.biquad_bl[2]
        };
        self.biquad_al[4] = {
            self.biquad_bl[4] = {
                self.biquad_ar[4] = {
                    self.biquad_br[4] = -self.biquad_br[2];
                    self.biquad_br[4]
                };
                self.biquad_ar[4]
            };
            self.biquad_bl[4]
        };
        self.biquad_al[5] = {
            self.biquad_bl[5] = {
                self.biquad_ar[5] = {
                    self.biquad_br[5] = 2.0 * (k * k - 1.0) * norm;
                    self.biquad_br[5]
                };
                self.biquad_ar[5]
            };
            self.biquad_bl[5]
        };
        self.biquad_al[6] = {
            self.biquad_bl[6] = {
                self.biquad_ar[6] = {
                    self.biquad_br[6] = (1.0 - k / self.biquad_br[1] + k * k) * norm;
                    self.biquad_br[6]
                };
                self.biquad_ar[6]
            };
            self.biquad_bl[6]
        };
        self.biquad_cl[0] = {
            self.biquad_dl[0] = {
                self.biquad_cr[0] = {
                    self.biquad_dr[0] = 0.032 / overallscale;
                    self.biquad_dr[0]
                };
                self.biquad_cr[0]
            };
            self.biquad_dl[0]
        };
        self.biquad_cl[1] = {
            self.biquad_dl[1] = {
                self.biquad_cr[1] = {
                    self.biquad_dr[1] = 0.0007;
                    self.biquad_dr[1]
                };
                self.biquad_cr[1]
            };
            self.biquad_dl[1]
        };
        k = f64::tan(std::f64::consts::PI * self.biquad_dr[0]);
        norm = 1.0 / (1.0 + k / self.biquad_dr[1] + k * k);
        self.biquad_cl[2] = {
            self.biquad_dl[2] = {
                self.biquad_cr[2] = {
                    self.biquad_dr[2] = k / self.biquad_dr[1] * norm;
                    self.biquad_dr[2]
                };
                self.biquad_cr[2]
            };
            self.biquad_dl[2]
        };
        self.biquad_cl[4] = {
            self.biquad_dl[4] = {
                self.biquad_cr[4] = {
                    self.biquad_dr[4] = -self.biquad_dr[2];
                    self.biquad_dr[4]
                };
                self.biquad_cr[4]
            };
            self.biquad_dl[4]
        };
        self.biquad_cl[5] = {
            self.biquad_dl[5] = {
                self.biquad_cr[5] = {
                    self.biquad_dr[5] = 2.0 * (k * k - 1.0) * norm;
                    self.biquad_dr[5]
                };
                self.biquad_cr[5]
            };
            self.biquad_dl[5]
        };
        self.biquad_cl[6] = {
            self.biquad_dl[6] = {
                self.biquad_cr[6] = {
                    self.biquad_dr[6] = (1.0 - k / self.biquad_dr[1] + k * k) * norm;
                    self.biquad_dr[6]
                };
                self.biquad_cr[6]
            };
            self.biquad_dl[6]
        };
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let highs_sample_l: f64;
            let highs_sample_r: f64;
            let mut temp_sample: f64;
            if self.flip {
                self.iir_mid_roller_al =
                    self.iir_mid_roller_al * (1.0 - roll_amount) + input_sample_l * roll_amount;
                self.iir_mid_roller_ar =
                    self.iir_mid_roller_ar * (1.0 - roll_amount) + input_sample_r * roll_amount;
                highs_sample_l = input_sample_l - self.iir_mid_roller_al;
                highs_sample_r = input_sample_r - self.iir_mid_roller_ar;
                self.iir_head_bump_al += input_sample_l * 0.05;
                self.iir_head_bump_ar += input_sample_r * 0.05;
                self.iir_head_bump_al -= self.iir_head_bump_al
                    * self.iir_head_bump_al
                    * self.iir_head_bump_al
                    * head_bump_freq;
                self.iir_head_bump_ar -= self.iir_head_bump_ar
                    * self.iir_head_bump_ar
                    * self.iir_head_bump_ar
                    * head_bump_freq;
                self.iir_head_bump_al = f64::sin(self.iir_head_bump_al);
                self.iir_head_bump_ar = f64::sin(self.iir_head_bump_ar);
                temp_sample = self.iir_head_bump_al * self.biquad_al[2] + self.biquad_al[7];
                self.biquad_al[7] = self.iir_head_bump_al * self.biquad_al[3]
                    - temp_sample * self.biquad_al[5]
                    + self.biquad_al[8];
                self.biquad_al[8] =
                    self.iir_head_bump_al * self.biquad_al[4] - temp_sample * self.biquad_al[6];
                self.iir_head_bump_al = temp_sample;
                self.iir_head_bump_al = self.iir_head_bump_al.clamp(-1.0, 1.0);
                self.iir_head_bump_al = f64::asin(self.iir_head_bump_al);
                temp_sample = self.iir_head_bump_ar * self.biquad_ar[2] + self.biquad_ar[7];
                self.biquad_ar[7] = self.iir_head_bump_ar * self.biquad_ar[3]
                    - temp_sample * self.biquad_ar[5]
                    + self.biquad_ar[8];
                self.biquad_ar[8] =
                    self.iir_head_bump_ar * self.biquad_ar[4] - temp_sample * self.biquad_ar[6];
                self.iir_head_bump_ar = temp_sample;
                self.iir_head_bump_ar = self.iir_head_bump_ar.clamp(-1.0, 1.0);
                self.iir_head_bump_ar = f64::asin(self.iir_head_bump_ar);
                input_sample_l = f64::sin(input_sample_l);
                temp_sample = input_sample_l * self.biquad_cl[2] + self.biquad_cl[7];
                self.biquad_cl[7] = input_sample_l * self.biquad_cl[3]
                    - temp_sample * self.biquad_cl[5]
                    + self.biquad_cl[8];
                self.biquad_cl[8] =
                    input_sample_l * self.biquad_cl[4] - temp_sample * self.biquad_cl[6];
                input_sample_l = temp_sample;
                input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                input_sample_l = f64::asin(input_sample_l);
                input_sample_r = f64::sin(input_sample_r);
                temp_sample = input_sample_r * self.biquad_cr[2] + self.biquad_cr[7];
                self.biquad_cr[7] = input_sample_r * self.biquad_cr[3]
                    - temp_sample * self.biquad_cr[5]
                    + self.biquad_cr[8];
                self.biquad_cr[8] =
                    input_sample_r * self.biquad_cr[4] - temp_sample * self.biquad_cr[6];
                input_sample_r = temp_sample;
                input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                input_sample_r = f64::asin(input_sample_r);
            } else {
                self.iir_mid_roller_bl =
                    self.iir_mid_roller_bl * (1.0 - roll_amount) + input_sample_l * roll_amount;
                self.iir_mid_roller_br =
                    self.iir_mid_roller_br * (1.0 - roll_amount) + input_sample_r * roll_amount;
                highs_sample_l = input_sample_l - self.iir_mid_roller_bl;
                highs_sample_r = input_sample_r - self.iir_mid_roller_br;
                self.iir_head_bump_bl += input_sample_l * 0.05;
                self.iir_head_bump_br += input_sample_r * 0.05;
                self.iir_head_bump_bl -= self.iir_head_bump_bl
                    * self.iir_head_bump_bl
                    * self.iir_head_bump_bl
                    * head_bump_freq;
                self.iir_head_bump_br -= self.iir_head_bump_br
                    * self.iir_head_bump_br
                    * self.iir_head_bump_br
                    * head_bump_freq;
                self.iir_head_bump_bl = f64::sin(self.iir_head_bump_bl);
                self.iir_head_bump_br = f64::sin(self.iir_head_bump_br);
                temp_sample = self.iir_head_bump_bl * self.biquad_bl[2] + self.biquad_bl[7];
                self.biquad_bl[7] = self.iir_head_bump_bl * self.biquad_bl[3]
                    - temp_sample * self.biquad_bl[5]
                    + self.biquad_bl[8];
                self.biquad_bl[8] =
                    self.iir_head_bump_bl * self.biquad_bl[4] - temp_sample * self.biquad_bl[6];
                self.iir_head_bump_bl = temp_sample;
                self.iir_head_bump_bl = self.iir_head_bump_bl.clamp(-1.0, 1.0);
                self.iir_head_bump_bl = f64::asin(self.iir_head_bump_bl);
                temp_sample = self.iir_head_bump_br * self.biquad_br[2] + self.biquad_br[7];
                self.biquad_br[7] = self.iir_head_bump_br * self.biquad_br[3]
                    - temp_sample * self.biquad_br[5]
                    + self.biquad_br[8];
                self.biquad_br[8] =
                    self.iir_head_bump_br * self.biquad_br[4] - temp_sample * self.biquad_br[6];
                self.iir_head_bump_br = temp_sample;
                self.iir_head_bump_br = self.iir_head_bump_br.clamp(-1.0, 1.0);
                self.iir_head_bump_br = f64::asin(self.iir_head_bump_br);
                input_sample_l = f64::sin(input_sample_l);
                temp_sample = input_sample_l * self.biquad_dl[2] + self.biquad_dl[7];
                self.biquad_dl[7] = input_sample_l * self.biquad_dl[3]
                    - temp_sample * self.biquad_dl[5]
                    + self.biquad_dl[8];
                self.biquad_dl[8] =
                    input_sample_l * self.biquad_dl[4] - temp_sample * self.biquad_dl[6];
                input_sample_l = temp_sample;
                input_sample_l = input_sample_l.clamp(-1.0, 1.0);
                input_sample_l = f64::asin(input_sample_l);
                input_sample_r = f64::sin(input_sample_r);
                temp_sample = input_sample_r * self.biquad_dr[2] + self.biquad_dr[7];
                self.biquad_dr[7] = input_sample_r * self.biquad_dr[3]
                    - temp_sample * self.biquad_dr[5]
                    + self.biquad_dr[8];
                self.biquad_dr[8] =
                    input_sample_r * self.biquad_dr[4] - temp_sample * self.biquad_dr[6];
                input_sample_r = temp_sample;
                input_sample_r = input_sample_r.clamp(-1.0, 1.0);
                input_sample_r = f64::asin(input_sample_r);
            }
            self.flip = !self.flip;
            let ground_sample_l: f64 = dry_sample_l - input_sample_l;
            let ground_sample_r: f64 = dry_sample_r - input_sample_r;
            if inputgain != 1.0 {
                input_sample_l *= inputgain;
                input_sample_r *= inputgain;
            }
            let mut apply_soften = f64::abs(highs_sample_l) * 1.57079633;
            if apply_soften > 1.57079633 {
                apply_soften = 1.57079633;
            }
            apply_soften = 1.0 - f64::cos(apply_soften);
            if highs_sample_l > 0.0 {
                input_sample_l -= apply_soften;
            }
            if highs_sample_l < 0.0 {
                input_sample_l += apply_soften;
            }
            apply_soften = f64::abs(highs_sample_r) * 1.57079633;
            if apply_soften > 1.57079633 {
                apply_soften = 1.57079633;
            }
            apply_soften = 1.0 - f64::cos(apply_soften);
            if highs_sample_r > 0.0 {
                input_sample_r -= apply_soften;
            }
            if highs_sample_r < 0.0 {
                input_sample_r += apply_soften;
            }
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
            let mut suppress: f64 = (1.0 - f64::abs(input_sample_l)) * 0.00013;
            if self.iir_head_bump_al > suppress {
                self.iir_head_bump_al -= suppress;
            }
            if self.iir_head_bump_al < -suppress {
                self.iir_head_bump_al += suppress;
            }
            if self.iir_head_bump_bl > suppress {
                self.iir_head_bump_bl -= suppress;
            }
            if self.iir_head_bump_bl < -suppress {
                self.iir_head_bump_bl += suppress;
            }
            suppress = (1.0 - f64::abs(input_sample_r)) * 0.00013;
            if self.iir_head_bump_ar > suppress {
                self.iir_head_bump_ar -= suppress;
            }
            if self.iir_head_bump_ar < -suppress {
                self.iir_head_bump_ar += suppress;
            }
            if self.iir_head_bump_br > suppress {
                self.iir_head_bump_br -= suppress;
            }
            if self.iir_head_bump_br < -suppress {
                self.iir_head_bump_br += suppress;
            }
            input_sample_l += ground_sample_l;
            input_sample_r += ground_sample_r;
            input_sample_l += (self.iir_head_bump_al + self.iir_head_bump_bl) * bumpgain;
            input_sample_r += (self.iir_head_bump_ar + self.iir_head_bump_br) * bumpgain;
            if self.last_sample_l >= 0.99 {
                if input_sample_l < 0.99 {
                    self.last_sample_l = 0.99 * softness + input_sample_l * (1.0 - softness);
                } else {
                    self.last_sample_l = 0.99;
                }
            }
            if self.last_sample_l <= -0.99 {
                if input_sample_l > -0.99 {
                    self.last_sample_l = -0.99 * softness + input_sample_l * (1.0 - softness);
                } else {
                    self.last_sample_l = -0.99;
                }
            }
            if input_sample_l > 0.99 {
                if self.last_sample_l < 0.99 {
                    input_sample_l = 0.99 * softness + self.last_sample_l * (1.0 - softness);
                } else {
                    input_sample_l = 0.99;
                }
            }
            if input_sample_l < -0.99 {
                if self.last_sample_l > -0.99 {
                    input_sample_l = -0.99 * softness + self.last_sample_l * (1.0 - softness);
                } else {
                    input_sample_l = -0.99;
                }
            }
            self.last_sample_l = input_sample_l;
            if self.last_sample_r >= 0.99 {
                if input_sample_r < 0.99 {
                    self.last_sample_r = 0.99 * softness + input_sample_r * (1.0 - softness);
                } else {
                    self.last_sample_r = 0.99;
                }
            }
            if self.last_sample_r <= -0.99 {
                if input_sample_r > -0.99 {
                    self.last_sample_r = -0.99 * softness + input_sample_r * (1.0 - softness);
                } else {
                    self.last_sample_r = -0.99;
                }
            }
            if input_sample_r > 0.99 {
                if self.last_sample_r < 0.99 {
                    input_sample_r = 0.99 * softness + self.last_sample_r * (1.0 - softness);
                } else {
                    input_sample_r = 0.99;
                }
            }
            if input_sample_r < -0.99 {
                if self.last_sample_r > -0.99 {
                    input_sample_r = -0.99 * softness + self.last_sample_r * (1.0 - softness);
                } else {
                    input_sample_r = -0.99;
                }
            }
            self.last_sample_r = input_sample_r;
            input_sample_l = input_sample_l.clamp(-0.99, 0.99);
            input_sample_r = input_sample_r.clamp(-0.99, 0.99);
            let mut expon: i32;
            expon = crate::noise::exponent(f64::from(input_sample_l as f32));
            crate::noise::xorshift(&mut self.noise.left);
            input_sample_l += (f64::from(self.noise.left) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            expon = crate::noise::exponent(f64::from(input_sample_r as f32));
            crate::noise::xorshift(&mut self.noise.right);
            input_sample_r += (f64::from(self.noise.right) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
