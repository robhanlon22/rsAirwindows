//! Pop2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Pop2",
    "rspopd",
    &[
        Parameter::new("Compres", 0.5),
        Parameter::new("Attack", 0.5),
        Parameter::new("Release", 0.5),
        Parameter::new("Drive", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    mu_vary_l: f64,
    mu_attack_l: f64,
    mu_new_speed_l: f64,
    mu_speed_al: f64,
    mu_speed_bl: f64,
    mu_coefficient_al: f64,
    mu_coefficient_bl: f64,
    mu_vary_r: f64,
    mu_attack_r: f64,
    mu_new_speed_r: f64,
    mu_speed_ar: f64,
    mu_speed_br: f64,
    mu_coefficient_ar: f64,
    mu_coefficient_br: f64,
    flip: bool,
    last_sample_l: f64,
    intermediate_l: [f64; 16],
    was_pos_clip_l: bool,
    was_neg_clip_l: bool,
    last_sample_r: f64,
    intermediate_r: [f64; 16],
    was_pos_clip_r: bool,
    was_neg_clip_r: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            mu_vary_l: 0.0,
            mu_attack_l: 0.0,
            mu_new_speed_l: 1000.0,
            mu_speed_al: 1000.0,
            mu_speed_bl: 1000.0,
            mu_coefficient_al: 1.0,
            mu_coefficient_bl: 1.0,
            mu_vary_r: 0.0,
            mu_attack_r: 0.0,
            mu_new_speed_r: 1000.0,
            mu_speed_ar: 1000.0,
            mu_speed_br: 1000.0,
            mu_coefficient_ar: 1.0,
            mu_coefficient_br: 1.0,
            flip: false,
            last_sample_l: 0.0,
            intermediate_l: [0.0; 16],
            was_pos_clip_l: false,
            was_neg_clip_l: false,
            last_sample_r: 0.0,
            intermediate_r: [0.0; 16],
            was_pos_clip_r: false,
            was_neg_clip_r: false,
        }
    }
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_compres, control_attack, control_release, control_drive, control_dry_wet] =
            params;
        let overallscale = crate::math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale) as i32;
        spacing = spacing.clamp(1, 16);
        let threshold: f64 = 1.0 - (1.0 - f64::powf(1.0 - f64::from(control_compres), 2.0)) * 0.9;
        let attack: f64 =
            (f64::powf(f64::from(control_attack), 4.0) * 100000.0 + 10.0) * overallscale;
        let release: f64 =
            (f64::powf(f64::from(control_release), 5.0) * 2000000.0 + 20.0) * overallscale;
        let max_release: f64 = release * 4.0;
        let mu_pre_gain: f64 = 1.0 / threshold;
        let mu_makeup_gain = f64::sqrt(1.0 / threshold) * f64::from(control_drive);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            input_sample_l *= mu_pre_gain;
            input_sample_r *= mu_pre_gain;
            if self.flip {
                if f64::abs(input_sample_l) > threshold {
                    self.mu_vary_l = threshold / f64::abs(input_sample_l);
                    self.mu_attack_l = f64::sqrt(f64::abs(self.mu_speed_al));
                    self.mu_coefficient_al *= self.mu_attack_l - 1.0;
                    if self.mu_vary_l < threshold {
                        self.mu_coefficient_al += threshold;
                    } else {
                        self.mu_coefficient_al += self.mu_vary_l;
                    }
                    self.mu_coefficient_al /= self.mu_attack_l;
                    self.mu_new_speed_l = self.mu_speed_al * (self.mu_speed_al - 1.0);
                    self.mu_new_speed_l += release;
                    self.mu_speed_al = self.mu_new_speed_l / self.mu_speed_al;
                    if self.mu_speed_al > max_release {
                        self.mu_speed_al = max_release;
                    }
                } else {
                    self.mu_coefficient_al *= self.mu_speed_al * self.mu_speed_al - 1.0;
                    self.mu_coefficient_al += 1.0;
                    self.mu_coefficient_al /= self.mu_speed_al * self.mu_speed_al;
                    self.mu_new_speed_l = self.mu_speed_al * (self.mu_speed_al - 1.0);
                    self.mu_new_speed_l += attack;
                    self.mu_speed_al = self.mu_new_speed_l / self.mu_speed_al;
                }
            } else if f64::abs(input_sample_l) > threshold {
                self.mu_vary_l = threshold / f64::abs(input_sample_l);
                self.mu_attack_l = f64::sqrt(f64::abs(self.mu_speed_bl));
                self.mu_coefficient_bl *= self.mu_attack_l - 1.0;
                if self.mu_vary_l < threshold {
                    self.mu_coefficient_bl += threshold;
                } else {
                    self.mu_coefficient_bl += self.mu_vary_l;
                }
                self.mu_coefficient_bl /= self.mu_attack_l;
                self.mu_new_speed_l = self.mu_speed_bl * (self.mu_speed_bl - 1.0);
                self.mu_new_speed_l += release;
                self.mu_speed_bl = self.mu_new_speed_l / self.mu_speed_bl;
                if self.mu_speed_bl > max_release {
                    self.mu_speed_bl = max_release;
                }
            } else {
                self.mu_coefficient_bl *= self.mu_speed_bl * self.mu_speed_bl - 1.0;
                self.mu_coefficient_bl += 1.0;
                self.mu_coefficient_bl /= self.mu_speed_bl * self.mu_speed_bl;
                self.mu_new_speed_l = self.mu_speed_bl * (self.mu_speed_bl - 1.0);
                self.mu_new_speed_l += attack;
                self.mu_speed_bl = self.mu_new_speed_l / self.mu_speed_bl;
            }
            if self.flip {
                if f64::abs(input_sample_r) > threshold {
                    self.mu_vary_r = threshold / f64::abs(input_sample_r);
                    self.mu_attack_r = f64::sqrt(f64::abs(self.mu_speed_ar));
                    self.mu_coefficient_ar *= self.mu_attack_r - 1.0;
                    if self.mu_vary_r < threshold {
                        self.mu_coefficient_ar += threshold;
                    } else {
                        self.mu_coefficient_ar += self.mu_vary_r;
                    }
                    self.mu_coefficient_ar /= self.mu_attack_r;
                    self.mu_new_speed_r = self.mu_speed_ar * (self.mu_speed_ar - 1.0);
                    self.mu_new_speed_r += release;
                    self.mu_speed_ar = self.mu_new_speed_r / self.mu_speed_ar;
                    if self.mu_speed_ar > max_release {
                        self.mu_speed_ar = max_release;
                    }
                } else {
                    self.mu_coefficient_ar *= self.mu_speed_ar * self.mu_speed_ar - 1.0;
                    self.mu_coefficient_ar += 1.0;
                    self.mu_coefficient_ar /= self.mu_speed_ar * self.mu_speed_ar;
                    self.mu_new_speed_r = self.mu_speed_ar * (self.mu_speed_ar - 1.0);
                    self.mu_new_speed_r += attack;
                    self.mu_speed_ar = self.mu_new_speed_r / self.mu_speed_ar;
                }
            } else if f64::abs(input_sample_r) > threshold {
                self.mu_vary_r = threshold / f64::abs(input_sample_r);
                self.mu_attack_r = f64::sqrt(f64::abs(self.mu_speed_br));
                self.mu_coefficient_br *= self.mu_attack_r - 1.0;
                if self.mu_vary_r < threshold {
                    self.mu_coefficient_br += threshold;
                } else {
                    self.mu_coefficient_br += self.mu_vary_r;
                }
                self.mu_coefficient_br /= self.mu_attack_r;
                self.mu_new_speed_r = self.mu_speed_br * (self.mu_speed_br - 1.0);
                self.mu_new_speed_r += release;
                self.mu_speed_br = self.mu_new_speed_r / self.mu_speed_br;
                if self.mu_speed_br > max_release {
                    self.mu_speed_br = max_release;
                }
            } else {
                self.mu_coefficient_br *= self.mu_speed_br * self.mu_speed_br - 1.0;
                self.mu_coefficient_br += 1.0;
                self.mu_coefficient_br /= self.mu_speed_br * self.mu_speed_br;
                self.mu_new_speed_r = self.mu_speed_br * (self.mu_speed_br - 1.0);
                self.mu_new_speed_r += attack;
                self.mu_speed_br = self.mu_new_speed_r / self.mu_speed_br;
            }
            if self.flip {
                input_sample_l *= f64::powf(self.mu_coefficient_al, 2.0);
                input_sample_r *= f64::powf(self.mu_coefficient_ar, 2.0);
            } else {
                input_sample_l *= f64::powf(self.mu_coefficient_bl, 2.0);
                input_sample_r *= f64::powf(self.mu_coefficient_br, 2.0);
            }
            input_sample_l *= mu_makeup_gain;
            input_sample_r *= mu_makeup_gain;
            self.flip = !self.flip;
            input_sample_l = input_sample_l.clamp(-4.0, 4.0);
            if self.was_pos_clip_l {
                if input_sample_l < self.last_sample_l {
                    self.last_sample_l = 0.7058208 + input_sample_l * 0.2609148;
                } else {
                    self.last_sample_l = 0.2491717 + self.last_sample_l * 0.7390851;
                }
            }
            self.was_pos_clip_l = false;
            if input_sample_l > 0.9549925859 {
                self.was_pos_clip_l = true;
                input_sample_l = 0.7058208 + self.last_sample_l * 0.2609148;
            }
            if self.was_neg_clip_l {
                if input_sample_l > self.last_sample_l {
                    self.last_sample_l = -0.7058208 + input_sample_l * 0.2609148;
                } else {
                    self.last_sample_l = -0.2491717 + self.last_sample_l * 0.7390851;
                }
            }
            self.was_neg_clip_l = false;
            if input_sample_l < -0.9549925859 {
                self.was_neg_clip_l = true;
                input_sample_l = -0.7058208 + self.last_sample_l * 0.2609148;
            }
            self.intermediate_l[spacing as usize] = input_sample_l;
            input_sample_l = self.last_sample_l;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_l[(x - 1) as usize] = self.intermediate_l[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_l = self.intermediate_l[0];
            input_sample_r = input_sample_r.clamp(-4.0, 4.0);
            if self.was_pos_clip_r {
                if input_sample_r < self.last_sample_r {
                    self.last_sample_r = 0.7058208 + input_sample_r * 0.2609148;
                } else {
                    self.last_sample_r = 0.2491717 + self.last_sample_r * 0.7390851;
                }
            }
            self.was_pos_clip_r = false;
            if input_sample_r > 0.9549925859 {
                self.was_pos_clip_r = true;
                input_sample_r = 0.7058208 + self.last_sample_r * 0.2609148;
            }
            if self.was_neg_clip_r {
                if input_sample_r > self.last_sample_r {
                    self.last_sample_r = -0.7058208 + input_sample_r * 0.2609148;
                } else {
                    self.last_sample_r = -0.2491717 + self.last_sample_r * 0.7390851;
                }
            }
            self.was_neg_clip_r = false;
            if input_sample_r < -0.9549925859 {
                self.was_neg_clip_r = true;
                input_sample_r = -0.7058208 + self.last_sample_r * 0.2609148;
            }
            self.intermediate_r[spacing as usize] = input_sample_r;
            input_sample_r = self.last_sample_r;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_r[(x - 1) as usize] = self.intermediate_r[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_r = self.intermediate_r[0];
            if wet < 1.0 {
                input_sample_l = dry_sample_l * (1.0 - wet) + input_sample_l * wet;
                input_sample_r = dry_sample_r * (1.0 - wet) + input_sample_r * wet;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
