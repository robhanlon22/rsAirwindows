//! Pop · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Pop",
    "rspopc",
    &[
        Parameter::new("Intenst", 0.3),
        Parameter::new("Output", 1.0),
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
    thicken_l: f64,
    previous_l: f64,
    previous2_l: f64,
    previous3_l: f64,
    previous4_l: f64,
    previous5_l: f64,
    d_l: Box<[f64]>,
    mu_vary_r: f64,
    mu_attack_r: f64,
    mu_new_speed_r: f64,
    mu_speed_ar: f64,
    mu_speed_br: f64,
    mu_coefficient_ar: f64,
    mu_coefficient_br: f64,
    thicken_r: f64,
    previous_r: f64,
    previous2_r: f64,
    previous3_r: f64,
    previous4_r: f64,
    previous5_r: f64,
    d_r: Box<[f64]>,
    delay: i32,
    flip: bool,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            mu_vary_l: 1.0,
            mu_attack_l: 0.0,
            mu_new_speed_l: 0.0,
            mu_speed_al: 10000.0,
            mu_speed_bl: 10000.0,
            mu_coefficient_al: 1.0,
            mu_coefficient_bl: 1.0,
            thicken_l: 1.0,
            previous_l: 0.0,
            previous2_l: 0.0,
            previous3_l: 0.0,
            previous4_l: 0.0,
            previous5_l: 0.0,
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 10001),
            mu_vary_r: 1.0,
            mu_attack_r: 0.0,
            mu_new_speed_r: 0.0,
            mu_speed_ar: 10000.0,
            mu_speed_br: 10000.0,
            mu_coefficient_ar: 1.0,
            mu_coefficient_br: 1.0,
            thicken_r: 1.0,
            previous_r: 0.0,
            previous2_r: 0.0,
            previous3_r: 0.0,
            previous4_r: 0.0,
            previous5_r: 0.0,
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 10001),
            delay: 0,
            flip: false,
        }
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_intenst, control_output, control_dry_wet] = params;
        let overallscale = crate::math::scale(sample_rate);
        let high_gain_offset = f64::powf(f64::from(control_intenst), 2.0) * 0.023;
        let threshold: f64 = 1.001 - (1.0 - f64::powf(1.0 - f64::from(control_intenst), 5.0));
        let mu_makeup_gain = f64::sqrt(1.0 / threshold);
        let mut release = f64::from(control_intenst) * 100000.0 + 300000.0;
        let mut maxdelay: i32 = (1450.0 * overallscale) as i32;
        if maxdelay > 9999 {
            maxdelay = 9999;
        }
        release /= overallscale;
        let fastest = f64::sqrt(release);
        let output = f64::from(control_output);
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.d_l[self.delay as usize] = input_sample_l;
            self.d_r[self.delay as usize] = input_sample_r;
            self.delay -= 1;
            if self.delay < 0 || self.delay > maxdelay {
                self.delay = maxdelay;
            }
            input_sample_l = input_sample_l * self.thicken_l
                + self.d_l[self.delay as usize] * (1.0 - self.thicken_l);
            input_sample_r = input_sample_r * self.thicken_r
                + self.d_r[self.delay as usize] * (1.0 - self.thicken_r);
            let mut lowest_sample_l: f64 = input_sample_l;
            if f64::abs(input_sample_l) > f64::abs(self.previous_l) {
                lowest_sample_l = self.previous_l;
            }
            if f64::abs(lowest_sample_l) > f64::abs(self.previous2_l) {
                lowest_sample_l = (lowest_sample_l + self.previous2_l) / 1.99;
            }
            if f64::abs(lowest_sample_l) > f64::abs(self.previous3_l) {
                lowest_sample_l = (lowest_sample_l + self.previous3_l) / 1.98;
            }
            if f64::abs(lowest_sample_l) > f64::abs(self.previous4_l) {
                lowest_sample_l = (lowest_sample_l + self.previous4_l) / 1.97;
            }
            if f64::abs(lowest_sample_l) > f64::abs(self.previous5_l) {
                lowest_sample_l = (lowest_sample_l + self.previous5_l) / 1.96;
            }
            self.previous5_l = self.previous4_l;
            self.previous4_l = self.previous3_l;
            self.previous3_l = self.previous2_l;
            self.previous2_l = self.previous_l;
            self.previous_l = input_sample_l;
            input_sample_l *= mu_makeup_gain;
            let mut punchiness_l: f64 = 0.95 - f64::abs(input_sample_l * 0.08);
            if punchiness_l < 0.65 {
                punchiness_l = 0.65;
            }
            let mut lowest_sample_r: f64 = input_sample_r;
            if f64::abs(input_sample_r) > f64::abs(self.previous_r) {
                lowest_sample_r = self.previous_r;
            }
            if f64::abs(lowest_sample_r) > f64::abs(self.previous2_r) {
                lowest_sample_r = (lowest_sample_r + self.previous2_r) / 1.99;
            }
            if f64::abs(lowest_sample_r) > f64::abs(self.previous3_r) {
                lowest_sample_r = (lowest_sample_r + self.previous3_r) / 1.98;
            }
            if f64::abs(lowest_sample_r) > f64::abs(self.previous4_r) {
                lowest_sample_r = (lowest_sample_r + self.previous4_r) / 1.97;
            }
            if f64::abs(lowest_sample_r) > f64::abs(self.previous5_r) {
                lowest_sample_r = (lowest_sample_r + self.previous5_r) / 1.96;
            }
            self.previous5_r = self.previous4_r;
            self.previous4_r = self.previous3_r;
            self.previous3_r = self.previous2_r;
            self.previous2_r = self.previous_r;
            self.previous_r = input_sample_r;
            input_sample_r *= mu_makeup_gain;
            let mut punchiness_r: f64 = 0.95 - f64::abs(input_sample_r * 0.08);
            if punchiness_r < 0.65 {
                punchiness_r = 0.65;
            }
            if self.flip {
                if f64::abs(lowest_sample_l) > threshold {
                    self.mu_vary_l = threshold / f64::abs(lowest_sample_l);
                    self.mu_attack_l = f64::sqrt(f64::abs(self.mu_speed_al));
                    self.mu_coefficient_al *= self.mu_attack_l - 1.0;
                    if self.mu_vary_l < threshold {
                        self.mu_coefficient_al += threshold;
                    } else {
                        self.mu_coefficient_al += self.mu_vary_l;
                    }
                    self.mu_coefficient_al /= self.mu_attack_l;
                } else {
                    self.mu_coefficient_al *= self.mu_speed_al * self.mu_speed_al - 1.0;
                    self.mu_coefficient_al += 1.0;
                    self.mu_coefficient_al /= self.mu_speed_al * self.mu_speed_al;
                }
                self.mu_new_speed_l = self.mu_speed_al * (self.mu_speed_al - 1.0);
                self.mu_new_speed_l =
                    self.mu_new_speed_l + f64::abs(lowest_sample_l * release) + fastest;
                self.mu_speed_al = self.mu_new_speed_l / self.mu_speed_al;
            } else {
                if f64::abs(lowest_sample_l) > threshold {
                    self.mu_vary_l = threshold / f64::abs(lowest_sample_l);
                    self.mu_attack_l = f64::sqrt(f64::abs(self.mu_speed_bl));
                    self.mu_coefficient_bl *= self.mu_attack_l - 1.0;
                    if self.mu_vary_l < threshold {
                        self.mu_coefficient_bl += threshold;
                    } else {
                        self.mu_coefficient_bl += self.mu_vary_l;
                    }
                    self.mu_coefficient_bl /= self.mu_attack_l;
                } else {
                    self.mu_coefficient_bl *= self.mu_speed_bl * self.mu_speed_bl - 1.0;
                    self.mu_coefficient_bl += 1.0;
                    self.mu_coefficient_bl /= self.mu_speed_bl * self.mu_speed_bl;
                }
                self.mu_new_speed_l = self.mu_speed_bl * (self.mu_speed_bl - 1.0);
                self.mu_new_speed_l =
                    self.mu_new_speed_l + f64::abs(lowest_sample_l * release) + fastest;
                self.mu_speed_bl = self.mu_new_speed_l / self.mu_speed_bl;
            }
            if self.flip {
                if f64::abs(lowest_sample_r) > threshold {
                    self.mu_vary_r = threshold / f64::abs(lowest_sample_r);
                    self.mu_attack_r = f64::sqrt(f64::abs(self.mu_speed_ar));
                    self.mu_coefficient_ar *= self.mu_attack_r - 1.0;
                    if self.mu_vary_r < threshold {
                        self.mu_coefficient_ar += threshold;
                    } else {
                        self.mu_coefficient_ar += self.mu_vary_r;
                    }
                    self.mu_coefficient_ar /= self.mu_attack_r;
                } else {
                    self.mu_coefficient_ar *= self.mu_speed_ar * self.mu_speed_ar - 1.0;
                    self.mu_coefficient_ar += 1.0;
                    self.mu_coefficient_ar /= self.mu_speed_ar * self.mu_speed_ar;
                }
                self.mu_new_speed_r = self.mu_speed_ar * (self.mu_speed_ar - 1.0);
                self.mu_new_speed_r =
                    self.mu_new_speed_r + f64::abs(lowest_sample_r * release) + fastest;
                self.mu_speed_ar = self.mu_new_speed_r / self.mu_speed_ar;
            } else {
                if f64::abs(lowest_sample_r) > threshold {
                    self.mu_vary_r = threshold / f64::abs(lowest_sample_r);
                    self.mu_attack_r = f64::sqrt(f64::abs(self.mu_speed_br));
                    self.mu_coefficient_br *= self.mu_attack_r - 1.0;
                    if self.mu_vary_r < threshold {
                        self.mu_coefficient_br += threshold;
                    } else {
                        self.mu_coefficient_br += self.mu_vary_r;
                    }
                    self.mu_coefficient_br /= self.mu_attack_r;
                } else {
                    self.mu_coefficient_br *= self.mu_speed_br * self.mu_speed_br - 1.0;
                    self.mu_coefficient_br += 1.0;
                    self.mu_coefficient_br /= self.mu_speed_br * self.mu_speed_br;
                }
                self.mu_new_speed_r = self.mu_speed_br * (self.mu_speed_br - 1.0);
                self.mu_new_speed_r =
                    self.mu_new_speed_r + f64::abs(lowest_sample_r * release) + fastest;
                self.mu_speed_br = self.mu_new_speed_r / self.mu_speed_br;
            }
            let mut coefficient_l: f64 = high_gain_offset;
            if self.flip {
                coefficient_l += f64::powf(self.mu_coefficient_al, 2.0);
            } else {
                coefficient_l += f64::powf(self.mu_coefficient_bl, 2.0);
            }
            input_sample_l *= coefficient_l;
            self.thicken_l = coefficient_l / 5.0 + punchiness_l;
            self.thicken_l = 1.0 - wet + wet * self.thicken_l;
            let mut coefficient_r: f64 = high_gain_offset;
            if self.flip {
                coefficient_r += f64::powf(self.mu_coefficient_ar, 2.0);
            } else {
                coefficient_r += f64::powf(self.mu_coefficient_br, 2.0);
            }
            input_sample_r *= coefficient_r;
            self.thicken_r = coefficient_r / 5.0 + punchiness_r;
            self.thicken_r = 1.0 - wet + wet * self.thicken_r;
            let mut bridgerectifier = f64::abs(input_sample_l);
            if bridgerectifier > 1.2533141373155 {
                bridgerectifier = 1.2533141373155;
            }
            bridgerectifier = f64::sin(bridgerectifier * f64::abs(bridgerectifier))
                / (if f64::abs(bridgerectifier) == 0.0 {
                    1.0
                } else {
                    f64::abs(bridgerectifier)
                });
            if input_sample_l > 0.0 {
                input_sample_l =
                    input_sample_l * coefficient_l + bridgerectifier * (1.0 - coefficient_l);
            } else {
                input_sample_l =
                    input_sample_l * coefficient_l - bridgerectifier * (1.0 - coefficient_l);
            }
            bridgerectifier = f64::abs(input_sample_r);
            if bridgerectifier > 1.2533141373155 {
                bridgerectifier = 1.2533141373155;
            }
            bridgerectifier = f64::sin(bridgerectifier * f64::abs(bridgerectifier))
                / (if f64::abs(bridgerectifier) == 0.0 {
                    1.0
                } else {
                    f64::abs(bridgerectifier)
                });
            if input_sample_r > 0.0 {
                input_sample_r =
                    input_sample_r * coefficient_r + bridgerectifier * (1.0 - coefficient_r);
            } else {
                input_sample_r =
                    input_sample_r * coefficient_r - bridgerectifier * (1.0 - coefficient_r);
            }
            self.flip = !self.flip;
            if output < 1.0 {
                input_sample_l *= output;
                input_sample_r *= output;
            }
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
