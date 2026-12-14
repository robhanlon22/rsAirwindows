//! BlockParty · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BlockParty",
    "rsblok",
    &[Parameter::new("Pound", 0.0), Parameter::new("Dry/Wet", 1.0)],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    mu_vary_l: f64,
    mu_attack_l: f64,
    mu_new_speed_l: f64,
    mu_speed_al: f64,
    mu_speed_bl: f64,
    mu_speed_cl: f64,
    mu_speed_dl: f64,
    mu_speed_el: f64,
    mu_coefficient_al: f64,
    mu_coefficient_bl: f64,
    mu_coefficient_cl: f64,
    mu_coefficient_dl: f64,
    mu_coefficient_el: f64,
    last_coefficient_al: f64,
    last_coefficient_bl: f64,
    last_coefficient_cl: f64,
    last_coefficient_dl: f64,
    merged_coefficients_l: f64,
    threshold_l: f64,
    threshold_bl: f64,
    mu_vary_r: f64,
    mu_attack_r: f64,
    mu_new_speed_r: f64,
    mu_speed_ar: f64,
    mu_speed_br: f64,
    mu_speed_cr: f64,
    mu_speed_dr: f64,
    mu_speed_er: f64,
    mu_coefficient_ar: f64,
    mu_coefficient_br: f64,
    mu_coefficient_cr: f64,
    mu_coefficient_dr: f64,
    mu_coefficient_er: f64,
    last_coefficient_ar: f64,
    last_coefficient_br: f64,
    last_coefficient_cr: f64,
    last_coefficient_dr: f64,
    merged_coefficients_r: f64,
    threshold_r: f64,
    threshold_br: f64,
    count: i32,
    fp_flip: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            mu_vary_l: 1.0,
            mu_attack_l: 0.0,
            mu_new_speed_l: 0.0,
            mu_speed_al: 10000.0,
            mu_speed_bl: 10000.0,
            mu_speed_cl: 10000.0,
            mu_speed_dl: 10000.0,
            mu_speed_el: 10000.0,
            mu_coefficient_al: 1.0,
            mu_coefficient_bl: 1.0,
            mu_coefficient_cl: 1.0,
            mu_coefficient_dl: 1.0,
            mu_coefficient_el: 1.0,
            last_coefficient_al: 1.0,
            last_coefficient_bl: 1.0,
            last_coefficient_cl: 1.0,
            last_coefficient_dl: 1.0,
            merged_coefficients_l: 1.0,
            threshold_l: 1.0,
            threshold_bl: 1.0,
            mu_vary_r: 1.0,
            mu_attack_r: 0.0,
            mu_new_speed_r: 0.0,
            mu_speed_ar: 10000.0,
            mu_speed_br: 10000.0,
            mu_speed_cr: 10000.0,
            mu_speed_dr: 10000.0,
            mu_speed_er: 10000.0,
            mu_coefficient_ar: 1.0,
            mu_coefficient_br: 1.0,
            mu_coefficient_cr: 1.0,
            mu_coefficient_dr: 1.0,
            mu_coefficient_er: 1.0,
            last_coefficient_ar: 1.0,
            last_coefficient_br: 1.0,
            last_coefficient_cr: 1.0,
            last_coefficient_dr: 1.0,
            merged_coefficients_r: 1.0,
            threshold_r: 1.0,
            threshold_br: 1.0,
            count: 1,
            fp_flip: true,
        }
    }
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
        let &[control_pound, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let targetthreshold: f64 =
            1.01 - (1.0 - f64::powf(1.0 - f64::from(control_pound) * 0.5, 4.0));
        let wet = f64::from(control_dry_wet);
        let mut voicing: f64 = 0.6180339887498949;
        if overallscale > 0.0 {
            voicing /= overallscale;
        }
        voicing = voicing.clamp(0.0, 1.0);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            let mut mu_makeup_gain_l: f64 = 1.0 / self.threshold_l;
            let out_makeup_gain_l = f64::sqrt(mu_makeup_gain_l);
            mu_makeup_gain_l += out_makeup_gain_l;
            mu_makeup_gain_l *= 0.5;
            let mut release_l: f64 = self.merged_coefficients_l * 32768.0;
            release_l /= overallscale;
            let fastest_l = f64::sqrt(release_l);
            let last_correction_l: f64 = self.merged_coefficients_l;
            let mut mu_makeup_gain_r: f64 = 1.0 / self.threshold_r;
            let out_makeup_gain_r = f64::sqrt(mu_makeup_gain_r);
            mu_makeup_gain_r += out_makeup_gain_r;
            mu_makeup_gain_r *= 0.5;
            let mut release_r: f64 = self.merged_coefficients_r * 32768.0;
            release_r /= overallscale;
            let fastest_r = f64::sqrt(release_r);
            let last_correction_r: f64 = self.merged_coefficients_r;
            if mu_makeup_gain_l != 1.0 {
                input_sample_l *= mu_makeup_gain_l;
            }
            if mu_makeup_gain_r != 1.0 {
                input_sample_r *= mu_makeup_gain_r;
            }
            if self.count < 1 || self.count > 3 {
                self.count = 1;
            }
            match self.count {
                1 => {
                    if f64::abs(input_sample_l) > self.threshold_l {
                        if input_sample_l > 0.0 {
                            input_sample_l =
                                input_sample_l * voicing + targetthreshold * (1.0 - voicing);
                            self.threshold_l = f64::abs(input_sample_l);
                        } else {
                            input_sample_l =
                                input_sample_l * voicing - targetthreshold * (1.0 - voicing);
                            self.threshold_l = f64::abs(input_sample_l);
                        }
                        self.mu_vary_l = targetthreshold / f64::abs(input_sample_l);
                        self.mu_attack_l = f64::sqrt(f64::abs(self.mu_speed_al));
                        self.mu_coefficient_al *= self.mu_attack_l - 1.0;
                        if self.mu_vary_l < self.threshold_l {
                            self.mu_coefficient_al += targetthreshold;
                        } else {
                            self.mu_coefficient_al += self.mu_vary_l;
                        }
                        self.mu_coefficient_al /= self.mu_attack_l;
                    } else {
                        self.threshold_l = targetthreshold;
                        self.mu_coefficient_al *= self.mu_speed_al * self.mu_speed_al - 1.0;
                        self.mu_coefficient_al += 1.0;
                        self.mu_coefficient_al /= self.mu_speed_al * self.mu_speed_al;
                    }
                    self.mu_new_speed_l = self.mu_speed_al * (self.mu_speed_al - 1.0);
                    self.mu_new_speed_l =
                        self.mu_new_speed_l + f64::abs(input_sample_l * release_l) + fastest_l;
                    self.mu_speed_al = self.mu_new_speed_l / self.mu_speed_al;
                    self.last_coefficient_al = f64::powf(self.mu_coefficient_al, 2.0);
                    self.merged_coefficients_l = self.last_coefficient_bl;
                    self.merged_coefficients_l += self.last_coefficient_al;
                    self.last_coefficient_al *= 1.0 - last_correction_l;
                    self.last_coefficient_al += self.mu_coefficient_al * last_correction_l;
                    self.last_coefficient_bl = self.last_coefficient_al;
                    if f64::abs(input_sample_r) > self.threshold_r {
                        if input_sample_r > 0.0 {
                            input_sample_r =
                                input_sample_r * voicing + targetthreshold * (1.0 - voicing);
                            self.threshold_r = f64::abs(input_sample_r);
                        } else {
                            input_sample_r =
                                input_sample_r * voicing - targetthreshold * (1.0 - voicing);
                            self.threshold_r = f64::abs(input_sample_r);
                        }
                        self.mu_vary_r = targetthreshold / f64::abs(input_sample_r);
                        self.mu_attack_r = f64::sqrt(f64::abs(self.mu_speed_ar));
                        self.mu_coefficient_ar *= self.mu_attack_r - 1.0;
                        if self.mu_vary_r < self.threshold_r {
                            self.mu_coefficient_ar += targetthreshold;
                        } else {
                            self.mu_coefficient_ar += self.mu_vary_r;
                        }
                        self.mu_coefficient_ar /= self.mu_attack_r;
                    } else {
                        self.threshold_r = targetthreshold;
                        self.mu_coefficient_ar *= self.mu_speed_ar * self.mu_speed_ar - 1.0;
                        self.mu_coefficient_ar += 1.0;
                        self.mu_coefficient_ar /= self.mu_speed_ar * self.mu_speed_ar;
                    }
                    self.mu_new_speed_r = self.mu_speed_ar * (self.mu_speed_ar - 1.0);
                    self.mu_new_speed_r =
                        self.mu_new_speed_r + f64::abs(input_sample_r * release_r) + fastest_r;
                    self.mu_speed_ar = self.mu_new_speed_r / self.mu_speed_ar;
                    self.last_coefficient_ar = f64::powf(self.mu_coefficient_ar, 2.0);
                    self.merged_coefficients_r = self.last_coefficient_br;
                    self.merged_coefficients_r += self.last_coefficient_ar;
                    self.last_coefficient_ar *= 1.0 - last_correction_r;
                    self.last_coefficient_ar += self.mu_coefficient_ar * last_correction_r;
                    self.last_coefficient_br = self.last_coefficient_ar;
                }
                2 => {
                    if f64::abs(input_sample_l) > self.threshold_l {
                        if input_sample_l > 0.0 {
                            input_sample_l =
                                input_sample_l * voicing + targetthreshold * (1.0 - voicing);
                            self.threshold_l = f64::abs(input_sample_l);
                        } else {
                            input_sample_l =
                                input_sample_l * voicing - targetthreshold * (1.0 - voicing);
                            self.threshold_l = f64::abs(input_sample_l);
                        }
                        self.mu_vary_l = targetthreshold / f64::abs(input_sample_l);
                        self.mu_attack_l = f64::sqrt(f64::abs(self.mu_speed_bl));
                        self.mu_coefficient_bl *= self.mu_attack_l - 1.0;
                        if self.mu_vary_l < self.threshold_l {
                            self.mu_coefficient_bl += targetthreshold;
                        } else {
                            self.mu_coefficient_bl += self.mu_vary_l;
                        }
                        self.mu_coefficient_bl /= self.mu_attack_l;
                    } else {
                        self.threshold_l = targetthreshold;
                        self.mu_coefficient_bl *= self.mu_speed_bl * self.mu_speed_bl - 1.0;
                        self.mu_coefficient_bl += 1.0;
                        self.mu_coefficient_bl /= self.mu_speed_bl * self.mu_speed_bl;
                    }
                    self.mu_new_speed_l = self.mu_speed_bl * (self.mu_speed_bl - 1.0);
                    self.mu_new_speed_l =
                        self.mu_new_speed_l + f64::abs(input_sample_l * release_l) + fastest_l;
                    self.mu_speed_bl = self.mu_new_speed_l / self.mu_speed_bl;
                    self.last_coefficient_al = f64::powf(self.mu_coefficient_bl, 2.0);
                    self.merged_coefficients_l = self.last_coefficient_bl;
                    self.merged_coefficients_l += self.last_coefficient_al;
                    self.last_coefficient_al *= 1.0 - last_correction_l;
                    self.last_coefficient_al += self.mu_coefficient_bl * last_correction_l;
                    self.last_coefficient_bl = self.last_coefficient_al;
                    if f64::abs(input_sample_r) > self.threshold_r {
                        if input_sample_r > 0.0 {
                            input_sample_r =
                                input_sample_r * voicing + targetthreshold * (1.0 - voicing);
                            self.threshold_r = f64::abs(input_sample_r);
                        } else {
                            input_sample_r =
                                input_sample_r * voicing - targetthreshold * (1.0 - voicing);
                            self.threshold_r = f64::abs(input_sample_r);
                        }
                        self.mu_vary_r = targetthreshold / f64::abs(input_sample_r);
                        self.mu_attack_r = f64::sqrt(f64::abs(self.mu_speed_br));
                        self.mu_coefficient_br *= self.mu_attack_r - 1.0;
                        if self.mu_vary_r < self.threshold_r {
                            self.mu_coefficient_br += targetthreshold;
                        } else {
                            self.mu_coefficient_br += self.mu_vary_r;
                        }
                        self.mu_coefficient_br /= self.mu_attack_r;
                    } else {
                        self.threshold_r = targetthreshold;
                        self.mu_coefficient_br *= self.mu_speed_br * self.mu_speed_br - 1.0;
                        self.mu_coefficient_br += 1.0;
                        self.mu_coefficient_br /= self.mu_speed_br * self.mu_speed_br;
                    }
                    self.mu_new_speed_r = self.mu_speed_br * (self.mu_speed_br - 1.0);
                    self.mu_new_speed_r =
                        self.mu_new_speed_r + f64::abs(input_sample_r * release_r) + fastest_r;
                    self.mu_speed_br = self.mu_new_speed_r / self.mu_speed_br;
                    self.last_coefficient_ar = f64::powf(self.mu_coefficient_br, 2.0);
                    self.merged_coefficients_r = self.last_coefficient_br;
                    self.merged_coefficients_r += self.last_coefficient_ar;
                    self.last_coefficient_ar *= 1.0 - last_correction_r;
                    self.last_coefficient_ar += self.mu_coefficient_br * last_correction_r;
                    self.last_coefficient_br = self.last_coefficient_ar;
                }
                3 => {
                    if f64::abs(input_sample_l) > self.threshold_l {
                        if input_sample_l > 0.0 {
                            input_sample_l =
                                input_sample_l * voicing + targetthreshold * (1.0 - voicing);
                            self.threshold_l = f64::abs(input_sample_l);
                        } else {
                            input_sample_l =
                                input_sample_l * voicing - targetthreshold * (1.0 - voicing);
                            self.threshold_l = f64::abs(input_sample_l);
                        }
                        self.mu_vary_l = targetthreshold / f64::abs(input_sample_l);
                        self.mu_attack_l = f64::sqrt(f64::abs(self.mu_speed_cl));
                        self.mu_coefficient_cl *= self.mu_attack_l - 1.0;
                        if self.mu_vary_l < self.threshold_l {
                            self.mu_coefficient_cl += targetthreshold;
                        } else {
                            self.mu_coefficient_cl += self.mu_vary_l;
                        }
                        self.mu_coefficient_cl /= self.mu_attack_l;
                    } else {
                        self.threshold_l = targetthreshold;
                        self.mu_coefficient_cl *= self.mu_speed_cl * self.mu_speed_cl - 1.0;
                        self.mu_coefficient_cl += 1.0;
                        self.mu_coefficient_cl /= self.mu_speed_cl * self.mu_speed_cl;
                    }
                    self.mu_new_speed_l = self.mu_speed_cl * (self.mu_speed_cl - 1.0);
                    self.mu_new_speed_l =
                        self.mu_new_speed_l + f64::abs(input_sample_l * release_l) + fastest_l;
                    self.mu_speed_cl = self.mu_new_speed_l / self.mu_speed_cl;
                    self.last_coefficient_al = f64::powf(self.mu_coefficient_cl, 2.0);
                    self.merged_coefficients_l = self.last_coefficient_bl;
                    self.merged_coefficients_l += self.last_coefficient_al;
                    self.last_coefficient_al *= 1.0 - last_correction_l;
                    self.last_coefficient_al += self.mu_coefficient_cl * last_correction_l;
                    self.last_coefficient_bl = self.last_coefficient_al;
                    if f64::abs(input_sample_r) > self.threshold_r {
                        if input_sample_r > 0.0 {
                            input_sample_r =
                                input_sample_r * voicing + targetthreshold * (1.0 - voicing);
                            self.threshold_r = f64::abs(input_sample_r);
                        } else {
                            input_sample_r =
                                input_sample_r * voicing - targetthreshold * (1.0 - voicing);
                            self.threshold_r = f64::abs(input_sample_r);
                        }
                        self.mu_vary_r = targetthreshold / f64::abs(input_sample_r);
                        self.mu_attack_r = f64::sqrt(f64::abs(self.mu_speed_cr));
                        self.mu_coefficient_cr *= self.mu_attack_r - 1.0;
                        if self.mu_vary_r < self.threshold_r {
                            self.mu_coefficient_cr += targetthreshold;
                        } else {
                            self.mu_coefficient_cr += self.mu_vary_r;
                        }
                        self.mu_coefficient_cr /= self.mu_attack_r;
                    } else {
                        self.threshold_r = targetthreshold;
                        self.mu_coefficient_cr *= self.mu_speed_cr * self.mu_speed_cr - 1.0;
                        self.mu_coefficient_cr += 1.0;
                        self.mu_coefficient_cr /= self.mu_speed_cr * self.mu_speed_cr;
                    }
                    self.mu_new_speed_r = self.mu_speed_cr * (self.mu_speed_cr - 1.0);
                    self.mu_new_speed_r =
                        self.mu_new_speed_r + f64::abs(input_sample_r * release_r) + fastest_r;
                    self.mu_speed_cr = self.mu_new_speed_r / self.mu_speed_cr;
                    self.last_coefficient_ar = f64::powf(self.mu_coefficient_cr, 2.0);
                    self.merged_coefficients_r = self.last_coefficient_br;
                    self.merged_coefficients_r += self.last_coefficient_ar;
                    self.last_coefficient_ar *= 1.0 - last_correction_r;
                    self.last_coefficient_ar += self.mu_coefficient_cr * last_correction_r;
                    self.last_coefficient_br = self.last_coefficient_ar;
                }
                _ => {}
            }
            self.count += 1;
            if self.fp_flip {
                if f64::abs(input_sample_l) > self.threshold_bl {
                    if input_sample_l > 0.0 {
                        input_sample_l =
                            input_sample_l * voicing + targetthreshold * (1.0 - voicing);
                        self.threshold_bl = f64::abs(input_sample_l);
                    } else {
                        input_sample_l =
                            input_sample_l * voicing - targetthreshold * (1.0 - voicing);
                        self.threshold_bl = f64::abs(input_sample_l);
                    }
                    self.mu_vary_l = targetthreshold / f64::abs(input_sample_l);
                    self.mu_attack_l = f64::sqrt(f64::abs(self.mu_speed_dl));
                    self.mu_coefficient_dl *= self.mu_attack_l - 1.0;
                    if self.mu_vary_l < self.threshold_bl {
                        self.mu_coefficient_dl += targetthreshold;
                    } else {
                        self.mu_coefficient_dl += self.mu_vary_l;
                    }
                    self.mu_coefficient_dl /= self.mu_attack_l;
                } else {
                    self.threshold_bl = targetthreshold;
                    self.mu_coefficient_dl *= self.mu_speed_dl * self.mu_speed_dl - 1.0;
                    self.mu_coefficient_dl += 1.0;
                    self.mu_coefficient_dl /= self.mu_speed_dl * self.mu_speed_dl;
                }
                self.mu_new_speed_l = self.mu_speed_dl * (self.mu_speed_dl - 1.0);
                self.mu_new_speed_l =
                    self.mu_new_speed_l + f64::abs(input_sample_l * release_l) + fastest_l;
                self.mu_speed_dl = self.mu_new_speed_l / self.mu_speed_dl;
                self.last_coefficient_cl = f64::powf(self.mu_coefficient_el, 2.0);
                self.merged_coefficients_l += self.last_coefficient_dl;
                self.merged_coefficients_l += self.last_coefficient_cl;
                self.last_coefficient_cl *= 1.0 - last_correction_l;
                self.last_coefficient_cl += self.mu_coefficient_dl * last_correction_l;
                self.last_coefficient_dl = self.last_coefficient_cl;
                if f64::abs(input_sample_r) > self.threshold_br {
                    if input_sample_r > 0.0 {
                        input_sample_r =
                            input_sample_r * voicing + targetthreshold * (1.0 - voicing);
                        self.threshold_br = f64::abs(input_sample_r);
                    } else {
                        input_sample_r =
                            input_sample_r * voicing - targetthreshold * (1.0 - voicing);
                        self.threshold_br = f64::abs(input_sample_r);
                    }
                    self.mu_vary_r = targetthreshold / f64::abs(input_sample_r);
                    self.mu_attack_r = f64::sqrt(f64::abs(self.mu_speed_dr));
                    self.mu_coefficient_dr *= self.mu_attack_r - 1.0;
                    if self.mu_vary_r < self.threshold_br {
                        self.mu_coefficient_dr += targetthreshold;
                    } else {
                        self.mu_coefficient_dr += self.mu_vary_r;
                    }
                    self.mu_coefficient_dr /= self.mu_attack_r;
                } else {
                    self.threshold_br = targetthreshold;
                    self.mu_coefficient_dr *= self.mu_speed_dr * self.mu_speed_dr - 1.0;
                    self.mu_coefficient_dr += 1.0;
                    self.mu_coefficient_dr /= self.mu_speed_dr * self.mu_speed_dr;
                }
                self.mu_new_speed_r = self.mu_speed_dr * (self.mu_speed_dr - 1.0);
                self.mu_new_speed_r =
                    self.mu_new_speed_r + f64::abs(input_sample_r * release_r) + fastest_r;
                self.mu_speed_dr = self.mu_new_speed_r / self.mu_speed_dr;
                self.last_coefficient_cr = f64::powf(self.mu_coefficient_er, 2.0);
                self.merged_coefficients_r += self.last_coefficient_dr;
                self.merged_coefficients_r += self.last_coefficient_cr;
                self.last_coefficient_cr *= 1.0 - last_correction_r;
                self.last_coefficient_cr += self.mu_coefficient_dr * last_correction_r;
                self.last_coefficient_dr = self.last_coefficient_cr;
            } else {
                if f64::abs(input_sample_l) > self.threshold_bl {
                    if input_sample_l > 0.0 {
                        input_sample_l =
                            input_sample_l * voicing + targetthreshold * (1.0 - voicing);
                        self.threshold_bl = f64::abs(input_sample_l);
                    } else {
                        input_sample_l =
                            input_sample_l * voicing - targetthreshold * (1.0 - voicing);
                        self.threshold_bl = f64::abs(input_sample_l);
                    }
                    self.mu_vary_l = targetthreshold / f64::abs(input_sample_l);
                    self.mu_attack_l = f64::sqrt(f64::abs(self.mu_speed_el));
                    self.mu_coefficient_el *= self.mu_attack_l - 1.0;
                    if self.mu_vary_l < self.threshold_bl {
                        self.mu_coefficient_el += targetthreshold;
                    } else {
                        self.mu_coefficient_el += self.mu_vary_l;
                    }
                    self.mu_coefficient_el /= self.mu_attack_l;
                } else {
                    self.threshold_bl = targetthreshold;
                    self.mu_coefficient_el *= self.mu_speed_el * self.mu_speed_el - 1.0;
                    self.mu_coefficient_el += 1.0;
                    self.mu_coefficient_el /= self.mu_speed_el * self.mu_speed_el;
                }
                self.mu_new_speed_l = self.mu_speed_el * (self.mu_speed_el - 1.0);
                self.mu_new_speed_l =
                    self.mu_new_speed_l + f64::abs(input_sample_l * release_l) + fastest_l;
                self.mu_speed_el = self.mu_new_speed_l / self.mu_speed_el;
                self.last_coefficient_cl = f64::powf(self.mu_coefficient_el, 2.0);
                self.merged_coefficients_l += self.last_coefficient_dl;
                self.merged_coefficients_l += self.last_coefficient_cl;
                self.last_coefficient_cl *= 1.0 - last_correction_l;
                self.last_coefficient_cl += self.mu_coefficient_el * last_correction_l;
                self.last_coefficient_dl = self.last_coefficient_cl;
                if f64::abs(input_sample_r) > self.threshold_br {
                    if input_sample_r > 0.0 {
                        input_sample_r =
                            input_sample_r * voicing + targetthreshold * (1.0 - voicing);
                        self.threshold_br = f64::abs(input_sample_r);
                    } else {
                        input_sample_r =
                            input_sample_r * voicing - targetthreshold * (1.0 - voicing);
                        self.threshold_br = f64::abs(input_sample_r);
                    }
                    self.mu_vary_r = targetthreshold / f64::abs(input_sample_r);
                    self.mu_attack_r = f64::sqrt(f64::abs(self.mu_speed_er));
                    self.mu_coefficient_er *= self.mu_attack_r - 1.0;
                    if self.mu_vary_r < self.threshold_br {
                        self.mu_coefficient_er += targetthreshold;
                    } else {
                        self.mu_coefficient_er += self.mu_vary_r;
                    }
                    self.mu_coefficient_er /= self.mu_attack_r;
                } else {
                    self.threshold_br = targetthreshold;
                    self.mu_coefficient_er *= self.mu_speed_er * self.mu_speed_er - 1.0;
                    self.mu_coefficient_er += 1.0;
                    self.mu_coefficient_er /= self.mu_speed_er * self.mu_speed_er;
                }
                self.mu_new_speed_r = self.mu_speed_er * (self.mu_speed_er - 1.0);
                self.mu_new_speed_r =
                    self.mu_new_speed_r + f64::abs(input_sample_r * release_r) + fastest_r;
                self.mu_speed_er = self.mu_new_speed_r / self.mu_speed_er;
                self.last_coefficient_cr = f64::powf(self.mu_coefficient_er, 2.0);
                self.merged_coefficients_r += self.last_coefficient_dr;
                self.merged_coefficients_r += self.last_coefficient_cr;
                self.last_coefficient_cr *= 1.0 - last_correction_r;
                self.last_coefficient_cr += self.mu_coefficient_er * last_correction_r;
                self.last_coefficient_dr = self.last_coefficient_cr;
            }
            self.merged_coefficients_l *= 0.25;
            input_sample_l *= self.merged_coefficients_l;
            self.merged_coefficients_r *= 0.25;
            input_sample_r *= self.merged_coefficients_r;
            if out_makeup_gain_l != 1.0 {
                input_sample_l *= out_makeup_gain_l;
            }
            if out_makeup_gain_r != 1.0 {
                input_sample_r *= out_makeup_gain_r;
            }
            self.fp_flip = !self.fp_flip;
            if wet < 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            input_sample_l = input_sample_l.clamp(-0.999, 0.999);
            input_sample_r = input_sample_r.clamp(-0.999, 0.999);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
