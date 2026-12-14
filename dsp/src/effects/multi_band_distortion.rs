//! MultiBandDistortion · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "MultiBandDistortion",
    "rsmbdt",
    &[
        Parameter::new("Freqcy", 0.5),
        Parameter::new("H Gain", 0.0).linear(0.0, 48.0).unit("dB"),
        Parameter::new("L Gain", 0.0).linear(0.0, 48.0).unit("dB"),
        Parameter::new("H Hard", 0.0),
        Parameter::new("L Hard", 0.0),
        Parameter::new("H Mtrx", 1.0),
        Parameter::new("L Mtrx", 1.0),
        Parameter::new("Stable", 1.0),
        Parameter::new("Output", 0.75)
            .curve(|x| (x - 1.0) * 48.0)
            .unit("dB"),
    ],
);

#[derive(Debug)]
struct State {
    ata_last3_sample_l: f64,
    ata_last2_sample_l: f64,
    ata_last1_sample_l: f64,
    ata_halfway_sample_l: f64,
    ata_half_dry_sample_l: f64,
    ata_half_diff_sample_l: f64,
    ata_al: f64,
    ata_bl: f64,
    ata_cl: f64,
    ata_decay_l: f64,
    ata_upsample_high_tweak_l: f64,
    ata_dry_sample_l: f64,
    ata_diff_sample_l: f64,
    iir_sample_al: f64,
    iir_sample_bl: f64,
    ata_flip: bool,
    ata_last3_sample_r: f64,
    ata_last2_sample_r: f64,
    ata_last1_sample_r: f64,
    ata_halfway_sample_r: f64,
    ata_half_dry_sample_r: f64,
    ata_half_diff_sample_r: f64,
    ata_ar: f64,
    ata_br: f64,
    ata_cr: f64,
    ata_decay_r: f64,
    ata_upsample_high_tweak_r: f64,
    ata_dry_sample_r: f64,
    ata_diff_sample_r: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            ata_last3_sample_l: 0.0,
            ata_last2_sample_l: 0.0,
            ata_last1_sample_l: 0.0,
            ata_halfway_sample_l: 0.0,
            ata_half_dry_sample_l: 0.0,
            ata_half_diff_sample_l: 0.0,
            ata_al: 0.0,
            ata_bl: 0.0,
            ata_cl: 0.0,
            ata_decay_l: 0.915965594177219,
            ata_upsample_high_tweak_l: 0.041421356237309505,
            ata_dry_sample_l: 0.0,
            ata_diff_sample_l: 0.0,
            iir_sample_al: 0.0,
            iir_sample_bl: 0.0,
            ata_flip: false,
            ata_last3_sample_r: 0.0,
            ata_last2_sample_r: 0.0,
            ata_last1_sample_r: 0.0,
            ata_halfway_sample_r: 0.0,
            ata_half_dry_sample_r: 0.0,
            ata_half_diff_sample_r: 0.0,
            ata_ar: 0.0,
            ata_br: 0.0,
            ata_cr: 0.0,
            ata_decay_r: 0.915965594177219,
            ata_upsample_high_tweak_r: 0.041421356237309505,
            ata_dry_sample_r: 0.0,
            ata_diff_sample_r: 0.0,
            iir_sample_ar: 0.0,
            iir_sample_br: 0.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<9> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 9],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_freqcy, control_h_gain, control_l_gain, control_h_hard, control_l_hard, control_h_mtrx, control_l_mtrx, control_stable, control_output] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let iir_amount = f64::powf(f64::from(control_freqcy), 3.0) / overallscale;
        let gain_h = f64::powf(10.0, f64::from(control_h_gain) * 48.0 / 20.0);
        let threshold_h = f64::from(control_h_hard);

        let hardness_h: f64 = if threshold_h < 1.0 {
            1.0 / (1.0 - threshold_h)
        } else {
            1e+21
        };
        let gain_l = f64::powf(10.0, f64::from(control_l_gain) * 48.0 / 20.0);
        let threshold_l = f64::from(control_l_hard);

        let hardness_l: f64 = if threshold_l < 1.0 {
            1.0 / (1.0 - threshold_l)
        } else {
            1e+21
        };
        let breakup: f64 = 1.5707963267949;
        let mut bridgerectifier: f64;
        let mut output_h = f64::from(control_h_mtrx);
        let mut output_l = f64::from(control_l_mtrx);
        let mut output_d = f64::from(control_stable) * 0.597;
        let outtrim: f64 = output_h + output_l + output_d;
        output_h *= outtrim;
        output_l *= outtrim;
        output_d *= outtrim;
        let output_global = f64::powf(10.0, (f64::from(control_output) - 1.0) * 48.0 / 20.0);
        let mut temp_hl: f64;
        let mut temp_ll: f64;
        let mut temp_hr: f64;
        let mut temp_lr: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            self.ata_dry_sample_l = input_sample_l;
            self.ata_halfway_sample_l = (input_sample_l
                + self.ata_last1_sample_l
                + (-self.ata_last2_sample_l + self.ata_last3_sample_l)
                    * self.ata_upsample_high_tweak_l)
                / 2.0;
            self.ata_half_dry_sample_l = self.ata_halfway_sample_l;
            self.ata_last3_sample_l = self.ata_last2_sample_l;
            self.ata_last2_sample_l = self.ata_last1_sample_l;
            self.ata_last1_sample_l = input_sample_l;
            self.ata_dry_sample_r = input_sample_r;
            self.ata_halfway_sample_r = (input_sample_r
                + self.ata_last1_sample_r
                + (-self.ata_last2_sample_r + self.ata_last3_sample_r)
                    * self.ata_upsample_high_tweak_r)
                / 2.0;
            self.ata_half_dry_sample_r = self.ata_halfway_sample_r;
            self.ata_last3_sample_r = self.ata_last2_sample_r;
            self.ata_last2_sample_r = self.ata_last1_sample_r;
            self.ata_last1_sample_r = input_sample_r;
            self.iir_sample_al =
                self.iir_sample_al * (1.0 - iir_amount) + self.ata_halfway_sample_l * iir_amount;
            temp_ll = self.iir_sample_al;
            temp_hl = self.ata_halfway_sample_l - self.iir_sample_al;
            self.iir_sample_ar =
                self.iir_sample_ar * (1.0 - iir_amount) + self.ata_halfway_sample_r * iir_amount;
            temp_lr = self.iir_sample_ar;
            temp_hr = self.ata_halfway_sample_r - self.iir_sample_ar;
            temp_hl *= gain_h;
            if f64::abs(temp_hl) > threshold_h {
                bridgerectifier = (f64::abs(temp_hl) - threshold_h) * hardness_h;
                if bridgerectifier > breakup {
                    bridgerectifier = breakup;
                }
                bridgerectifier = f64::sin(bridgerectifier) / hardness_h;
                if temp_hl > 0.0 {
                    temp_hl = bridgerectifier + threshold_h;
                } else {
                    temp_hl = -(bridgerectifier + threshold_h);
                }
            }
            temp_hr *= gain_h;
            if f64::abs(temp_hr) > threshold_h {
                bridgerectifier = (f64::abs(temp_hr) - threshold_h) * hardness_h;
                if bridgerectifier > breakup {
                    bridgerectifier = breakup;
                }
                bridgerectifier = f64::sin(bridgerectifier) / hardness_h;
                if temp_hr > 0.0 {
                    temp_hr = bridgerectifier + threshold_h;
                } else {
                    temp_hr = -(bridgerectifier + threshold_h);
                }
            }
            temp_ll *= gain_l;
            if f64::abs(temp_ll) > threshold_l {
                bridgerectifier = (f64::abs(temp_ll) - threshold_l) * hardness_l;
                if bridgerectifier > breakup {
                    bridgerectifier = breakup;
                }
                bridgerectifier = f64::sin(bridgerectifier) / hardness_l;
                if temp_ll > 0.0 {
                    temp_ll = bridgerectifier + threshold_l;
                } else {
                    temp_ll = -(bridgerectifier + threshold_l);
                }
            }
            temp_lr *= gain_l;
            if f64::abs(temp_lr) > threshold_l {
                bridgerectifier = (f64::abs(temp_lr) - threshold_l) * hardness_l;
                if bridgerectifier > breakup {
                    bridgerectifier = breakup;
                }
                bridgerectifier = f64::sin(bridgerectifier) / hardness_l;
                if temp_lr > 0.0 {
                    temp_lr = bridgerectifier + threshold_l;
                } else {
                    temp_lr = -(bridgerectifier + threshold_l);
                }
            }
            self.ata_halfway_sample_l = temp_ll * output_l + temp_hl * output_h;
            self.ata_halfway_sample_r = temp_lr * output_l + temp_hr * output_h;
            self.iir_sample_bl =
                self.iir_sample_bl * (1.0 - iir_amount) + input_sample_l * iir_amount;
            temp_ll = self.iir_sample_bl;
            temp_hl = input_sample_l - self.iir_sample_bl;
            self.iir_sample_br =
                self.iir_sample_br * (1.0 - iir_amount) + input_sample_r * iir_amount;
            temp_lr = self.iir_sample_br;
            temp_hr = input_sample_r - self.iir_sample_br;
            temp_hl *= gain_h;
            if f64::abs(temp_hl) > threshold_h {
                bridgerectifier = (f64::abs(temp_hl) - threshold_h) * hardness_h;
                if bridgerectifier > breakup {
                    bridgerectifier = breakup;
                }
                bridgerectifier = f64::sin(bridgerectifier) / hardness_h;
                if temp_hl > 0.0 {
                    temp_hl = bridgerectifier + threshold_h;
                } else {
                    temp_hl = -(bridgerectifier + threshold_h);
                }
            }
            temp_hr *= gain_h;
            if f64::abs(temp_hr) > threshold_h {
                bridgerectifier = (f64::abs(temp_hr) - threshold_h) * hardness_h;
                if bridgerectifier > breakup {
                    bridgerectifier = breakup;
                }
                bridgerectifier = f64::sin(bridgerectifier) / hardness_h;
                if temp_hr > 0.0 {
                    temp_hr = bridgerectifier + threshold_h;
                } else {
                    temp_hr = -(bridgerectifier + threshold_h);
                }
            }
            temp_ll *= gain_l;
            if f64::abs(temp_ll) > threshold_l {
                bridgerectifier = (f64::abs(temp_ll) - threshold_l) * hardness_l;
                if bridgerectifier > breakup {
                    bridgerectifier = breakup;
                }
                bridgerectifier = f64::sin(bridgerectifier) / hardness_l;
                if temp_ll > 0.0 {
                    temp_ll = bridgerectifier + threshold_l;
                } else {
                    temp_ll = -(bridgerectifier + threshold_l);
                }
            }
            temp_lr *= gain_l;
            if f64::abs(temp_lr) > threshold_l {
                bridgerectifier = (f64::abs(temp_lr) - threshold_l) * hardness_l;
                if bridgerectifier > breakup {
                    bridgerectifier = breakup;
                }
                bridgerectifier = f64::sin(bridgerectifier) / hardness_l;
                if temp_lr > 0.0 {
                    temp_lr = bridgerectifier + threshold_l;
                } else {
                    temp_lr = -(bridgerectifier + threshold_l);
                }
            }
            input_sample_l = temp_ll * output_l + temp_hl * output_h;
            input_sample_r = temp_lr * output_l + temp_hr * output_h;
            self.ata_cl = self.ata_halfway_sample_l - self.ata_half_dry_sample_l;
            if self.ata_flip {
                self.ata_al *= self.ata_decay_l;
                self.ata_bl *= self.ata_decay_l;
                self.ata_al += self.ata_cl;
                self.ata_bl -= self.ata_cl;
                self.ata_cl = self.ata_al;
            } else {
                self.ata_bl *= self.ata_decay_l;
                self.ata_al *= self.ata_decay_l;
                self.ata_bl += self.ata_cl;
                self.ata_al -= self.ata_cl;
                self.ata_cl = self.ata_bl;
            }
            self.ata_half_diff_sample_l = self.ata_cl * self.ata_decay_l;
            self.ata_cr = self.ata_halfway_sample_r - self.ata_half_dry_sample_r;
            if self.ata_flip {
                self.ata_ar *= self.ata_decay_r;
                self.ata_br *= self.ata_decay_r;
                self.ata_ar += self.ata_cr;
                self.ata_br -= self.ata_cr;
                self.ata_cr = self.ata_ar;
            } else {
                self.ata_br *= self.ata_decay_r;
                self.ata_ar *= self.ata_decay_r;
                self.ata_br += self.ata_cr;
                self.ata_ar -= self.ata_cr;
                self.ata_cr = self.ata_br;
            }
            self.ata_half_diff_sample_r = self.ata_cr * self.ata_decay_r;
            self.ata_cl = input_sample_l - self.ata_dry_sample_l;
            if self.ata_flip {
                self.ata_al *= self.ata_decay_l;
                self.ata_bl *= self.ata_decay_l;
                self.ata_al += self.ata_cl;
                self.ata_bl -= self.ata_cl;
                self.ata_cl = self.ata_al;
            } else {
                self.ata_bl *= self.ata_decay_l;
                self.ata_al *= self.ata_decay_l;
                self.ata_bl += self.ata_cl;
                self.ata_al -= self.ata_cl;
                self.ata_cl = self.ata_bl;
            }
            self.ata_diff_sample_l = self.ata_cl * self.ata_decay_l;
            self.ata_cr = input_sample_r - self.ata_dry_sample_r;
            if self.ata_flip {
                self.ata_ar *= self.ata_decay_r;
                self.ata_br *= self.ata_decay_r;
                self.ata_ar += self.ata_cr;
                self.ata_br -= self.ata_cr;
                self.ata_cr = self.ata_ar;
            } else {
                self.ata_br *= self.ata_decay_r;
                self.ata_ar *= self.ata_decay_r;
                self.ata_br += self.ata_cr;
                self.ata_ar -= self.ata_cr;
                self.ata_cr = self.ata_br;
            }
            self.ata_diff_sample_r = self.ata_cr * self.ata_decay_r;
            self.ata_flip = !self.ata_flip;
            input_sample_l = self.ata_dry_sample_l * output_d;
            input_sample_l += self.ata_diff_sample_l + self.ata_half_diff_sample_l;
            input_sample_r = self.ata_dry_sample_r * output_d;
            input_sample_r += self.ata_diff_sample_r + self.ata_half_diff_sample_r;
            input_sample_l *= output_global;
            input_sample_r *= output_global;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
