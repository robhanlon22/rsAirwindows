//! ToTape6 · Airwindows (MIT)
#![forbid(unsafe_code)]
#![expect(
    clippy::approx_constant,
    reason = "Keep the rounded coefficients used by the original processor"
)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, buffer, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ToTape6",
    "rstotu",
    &[
        Parameter::new("Input", 0.5)
            .curve(|x| (x - 0.5) * 24.0)
            .unit("dB"),
        Parameter::new("Soften", 0.5),
        Parameter::new("Head B", 0.5),
        Parameter::new("Flutter", 0.5),
        Parameter::new("Output", 0.5)
            .curve(|x| (x - 0.5) * 24.0)
            .unit("dB"),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    d_l: Box<[f64]>,
    d_r: Box<[f64]>,
    gcount: i32,
    rateof: f64,
    sweep: f64,
    nextmax: f64,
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
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            d_l: buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 502),
            d_r: buffer(old.map(|s| &mut s.d_r), 0.0, 502),
            gcount: 0,
            rateof: 0.5,
            sweep: std::f64::consts::PI,
            nextmax: 0.5,
            iir_mid_roller_al: 0.0,
            iir_mid_roller_bl: 0.0,
            iir_head_bump_al: 0.0,
            iir_head_bump_bl: 0.0,
            iir_mid_roller_ar: 0.0,
            iir_mid_roller_br: 0.0,
            iir_head_bump_ar: 0.0,
            iir_head_bump_br: 0.0,
            biquad_al: [0.0; 9],
            biquad_bl: [0.0; 9],
            biquad_cl: [0.0; 9],
            biquad_dl: [0.0; 9],
            biquad_ar: [0.0; 9],
            biquad_br: [0.0; 9],
            biquad_cr: [0.0; 9],
            biquad_dr: [0.0; 9],
            flip: false,
            last_sample_l: 0.0,
            last_sample_r: 0.0,
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[
            control_input,
            control_soften,
            control_head_b,
            control_flutter,
            control_output,
            control_dry_wet,
        ] = params;
        let overallscale = math::scale(sample_rate);
        let inputgain = f64::powf(10.0, (f64::from(control_input) - 0.5) * 24.0 / 20.0);
        let soften_control = f64::powf(f64::from(control_soften), 2.0);
        let roll_amount: f64 = (1.0 - soften_control * 0.45) / overallscale;
        let head_bump_control = f64::from(control_head_b) * 0.25 * inputgain;
        let head_bump_freq: f64 = 0.12 / overallscale;
        self.biquad_al[0] = {
            self.biquad_bl[0] = {
                self.biquad_ar[0] = {
                    self.biquad_br[0] = 0.007 / overallscale;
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
        let depth = f64::powf(f64::from(control_flutter), 2.0) * overallscale * 70.0;
        let fluttertrim: f64 = 0.0024 * f64::powf(f64::from(control_flutter), 2.0) / overallscale;
        let outputgain = f64::powf(10.0, (f64::from(control_output) - 0.5) * 24.0 / 20.0);
        let refclip: f64 = 0.99;
        let softness: f64 = 0.6180339887498949;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            if inputgain < 1.0 {
                input_sample_l *= inputgain;
                input_sample_r *= inputgain;
            }
            let flutterrandy: f64 = f64::from(self.noise.left) / noise::UINT_MAX;
            if self.gcount < 0 || self.gcount > 499 {
                self.gcount = 499;
            }
            self.d_l[self.gcount as usize] = input_sample_l;
            self.d_r[self.gcount as usize] = input_sample_r;
            let mut count: i32 = self.gcount;
            if depth != 0.0 {
                let offset: f64 =
                    depth + depth * f64::powf(self.rateof, 2.0) * f64::sin(self.sweep);
                count = i32::wrapping_add(count, f64::floor(offset) as i32);
                input_sample_l = self.d_l[(count - (if count > 499 { 500 } else { 0 })) as usize]
                    * (1.0 - (offset - f64::floor(offset)));
                input_sample_r = self.d_r[(count - (if count > 499 { 500 } else { 0 })) as usize]
                    * (1.0 - (offset - f64::floor(offset)));
                input_sample_l += self.d_l
                    [(count + 1 - (if count + 1 > 499 { 500 } else { 0 })) as usize]
                    * (offset - f64::floor(offset));
                input_sample_r += self.d_r
                    [(count + 1 - (if count + 1 > 499 { 500 } else { 0 })) as usize]
                    * (offset - f64::floor(offset));
                self.rateof = self.rateof * (1.0 - fluttertrim) + self.nextmax * fluttertrim;
                self.sweep += self.rateof * fluttertrim;
                if self.sweep >= std::f64::consts::PI * 2.0 {
                    self.sweep -= std::f64::consts::PI;
                    self.nextmax = 0.24 + flutterrandy * 0.74;
                }
            }
            self.gcount -= 1;
            let vib_dry_sample_l: f64 = input_sample_l;
            let vib_dry_sample_r: f64 = input_sample_r;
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
            let ground_sample_l: f64 = vib_dry_sample_l - input_sample_l;
            let ground_sample_r: f64 = vib_dry_sample_r - input_sample_r;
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
            input_sample_l += (self.iir_head_bump_al + self.iir_head_bump_bl) * head_bump_control;
            input_sample_r += (self.iir_head_bump_ar + self.iir_head_bump_br) * head_bump_control;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            let mut mojo = f64::powf(f64::abs(input_sample_l), 0.25);
            if mojo > 0.0 {
                input_sample_l =
                    f64::sin(input_sample_l * mojo * std::f64::consts::PI * 0.5) / mojo;
            }
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            mojo = f64::powf(f64::abs(input_sample_r), 0.25);
            if mojo > 0.0 {
                input_sample_r =
                    f64::sin(input_sample_r * mojo * std::f64::consts::PI * 0.5) / mojo;
            }
            input_sample_l += ground_sample_l;
            input_sample_r += ground_sample_r;
            if outputgain != 1.0 {
                input_sample_l *= outputgain;
                input_sample_r *= outputgain;
            }
            if self.last_sample_l >= refclip {
                if input_sample_l < refclip {
                    self.last_sample_l = refclip * softness + input_sample_l * (1.0 - softness);
                } else {
                    self.last_sample_l = refclip;
                }
            }
            if self.last_sample_l <= -refclip {
                if input_sample_l > -refclip {
                    self.last_sample_l = -refclip * softness + input_sample_l * (1.0 - softness);
                } else {
                    self.last_sample_l = -refclip;
                }
            }
            if input_sample_l > refclip {
                if self.last_sample_l < refclip {
                    input_sample_l = refclip * softness + self.last_sample_l * (1.0 - softness);
                } else {
                    input_sample_l = refclip;
                }
            }
            if input_sample_l < -refclip {
                if self.last_sample_l > -refclip {
                    input_sample_l = -refclip * softness + self.last_sample_l * (1.0 - softness);
                } else {
                    input_sample_l = -refclip;
                }
            }
            self.last_sample_l = input_sample_l;
            if self.last_sample_r >= refclip {
                if input_sample_r < refclip {
                    self.last_sample_r = refclip * softness + input_sample_r * (1.0 - softness);
                } else {
                    self.last_sample_r = refclip;
                }
            }
            if self.last_sample_r <= -refclip {
                if input_sample_r > -refclip {
                    self.last_sample_r = -refclip * softness + input_sample_r * (1.0 - softness);
                } else {
                    self.last_sample_r = -refclip;
                }
            }
            if input_sample_r > refclip {
                if self.last_sample_r < refclip {
                    input_sample_r = refclip * softness + self.last_sample_r * (1.0 - softness);
                } else {
                    input_sample_r = refclip;
                }
            }
            if input_sample_r < -refclip {
                if self.last_sample_r > -refclip {
                    input_sample_r = -refclip * softness + self.last_sample_r * (1.0 - softness);
                } else {
                    input_sample_r = -refclip;
                }
            }
            self.last_sample_r = input_sample_r;
            if input_sample_l > refclip {
                input_sample_l = refclip;
            }
            if input_sample_l < -refclip {
                input_sample_l = -refclip;
            }
            if input_sample_r > refclip {
                input_sample_r = refclip;
            }
            if input_sample_r < -refclip {
                input_sample_r = -refclip;
            }
            let mixed = math::mix(
                [dry_sample_l, dry_sample_r],
                [input_sample_l, input_sample_r],
                wet,
            );
            [*left_sample, *right_sample] = self.noise.output(mixed, precision);
        }
    }
}
