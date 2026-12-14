//! Thunder · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Thunder",
    "rsthun",
    &[
        Parameter::new("Thunder", 0.0),
        Parameter::new("Output Trim", 1.0).decibels(),
    ],
);

#[derive(Debug)]
struct State {
    mu_vary: f64,
    mu_attack: f64,
    mu_new_speed: f64,
    mu_speed_a: f64,
    mu_speed_b: f64,
    mu_coefficient_a: f64,
    mu_coefficient_b: f64,
    gate_l: f64,
    gate_r: f64,
    iir_sample_al: f64,
    iir_sample_bl: f64,
    iir_sample_ar: f64,
    iir_sample_br: f64,
    iir_sample_am: f64,
    iir_sample_bm: f64,
    iir_sample_cm: f64,
    noise: crate::noise::Stereo,
    flip: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            mu_vary: 1.0,
            mu_attack: 0.0,
            mu_new_speed: 0.0,
            mu_speed_a: 10000.0,
            mu_speed_b: 10000.0,
            mu_coefficient_a: 1.0,
            mu_coefficient_b: 1.0,
            gate_l: 0.0,
            gate_r: 0.0,
            iir_sample_al: 0.0,
            iir_sample_bl: 0.0,
            iir_sample_ar: 0.0,
            iir_sample_br: 0.0,
            iir_sample_am: 0.0,
            iir_sample_bm: 0.0,
            iir_sample_cm: 0.0,
            noise: crate::noise::Stereo::default(),
            flip: false,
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
        let &[control_thunder, control_output_trim] = params;
        let overallscale = crate::math::scale(sample_rate);
        let thunder = f64::from(control_thunder) * 0.4;
        let mut threshold: f64 = 1.0 - thunder * 2.0;
        if threshold < 0.01 {
            threshold = 0.01;
        }
        let mu_makeup_gain: f64 = 1.0 / threshold;
        let mut release = f64::powf(1.28 - thunder, 5.0) * 32768.0;
        release /= overallscale;
        let fastest = f64::sqrt(release);
        let eq: f64 = 0.0275 / sample_rate * 32000.0;
        let dcblock: f64 = eq / 300.0;
        let basstrim: f64 = 0.01 / eq + 1.0;
        let output_gain = f64::from(control_output_trim);
        let mut coefficient: f64;
        let mut input_sense: f64;
        let mut result_l: f64;
        let mut result_r: f64;
        let mut result_m: f64;

        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            input_sample_l *= mu_makeup_gain;
            input_sample_r *= mu_makeup_gain;
            if self.gate_l < f64::abs(input_sample_l) {
                self.gate_l = input_sample_l;
            } else {
                self.gate_l -= dcblock;
            }
            if self.gate_r < f64::abs(input_sample_r) {
                self.gate_r = input_sample_r;
            } else {
                self.gate_r -= dcblock;
            }
            self.iir_sample_al += input_sample_l * eq * thunder;
            self.iir_sample_al -= self.iir_sample_al * self.iir_sample_al * self.iir_sample_al * eq;
            if self.iir_sample_al > self.gate_l {
                self.iir_sample_al -= dcblock;
            }
            if self.iir_sample_al < -self.gate_l {
                self.iir_sample_al += dcblock;
            }
            result_l = self.iir_sample_al * basstrim;
            self.iir_sample_bl = self.iir_sample_bl * (1.0 - eq) + result_l * eq;
            result_l = self.iir_sample_bl;
            self.iir_sample_ar += input_sample_r * eq * thunder;
            self.iir_sample_ar -= self.iir_sample_ar * self.iir_sample_ar * self.iir_sample_ar * eq;
            if self.iir_sample_ar > self.gate_r {
                self.iir_sample_ar -= dcblock;
            }
            if self.iir_sample_ar < -self.gate_r {
                self.iir_sample_ar += dcblock;
            }
            result_r = self.iir_sample_ar * basstrim;
            self.iir_sample_br = self.iir_sample_br * (1.0 - eq) + result_r * eq;
            result_r = self.iir_sample_br;
            self.iir_sample_am += (input_sample_l + input_sample_r) * eq * thunder;
            self.iir_sample_am -= self.iir_sample_am * self.iir_sample_am * self.iir_sample_am * eq;
            result_m = self.iir_sample_am * basstrim;
            self.iir_sample_bm = self.iir_sample_bm * (1.0 - eq) + result_m * eq;
            result_m = self.iir_sample_bm;
            self.iir_sample_cm = self.iir_sample_cm * (1.0 - eq) + result_m * eq;
            result_m = f64::abs(self.iir_sample_cm);
            input_sample_l -= self.iir_sample_bl * thunder;
            input_sample_r -= self.iir_sample_br * thunder;
            input_sense = f64::abs(input_sample_l);
            if f64::abs(input_sample_r) > input_sense {
                input_sense = f64::abs(input_sample_r);
            }
            if self.flip {
                if input_sense > threshold {
                    self.mu_vary = threshold / input_sense;
                    self.mu_attack = f64::sqrt(f64::abs(self.mu_speed_a));
                    self.mu_coefficient_a *= self.mu_attack - 1.0;
                    if self.mu_vary < threshold {
                        self.mu_coefficient_a += threshold;
                    } else {
                        self.mu_coefficient_a += self.mu_vary;
                    }
                    self.mu_coefficient_a /= self.mu_attack;
                } else {
                    self.mu_coefficient_a *= self.mu_speed_a * self.mu_speed_a - 1.0;
                    self.mu_coefficient_a += 1.0;
                    self.mu_coefficient_a /= self.mu_speed_a * self.mu_speed_a;
                }
                self.mu_new_speed = self.mu_speed_a * (self.mu_speed_a - 1.0);
                self.mu_new_speed = self.mu_new_speed + f64::abs(input_sense * release) + fastest;
                self.mu_speed_a = self.mu_new_speed / self.mu_speed_a;
            } else {
                if input_sense > threshold {
                    self.mu_vary = threshold / input_sense;
                    self.mu_attack = f64::sqrt(f64::abs(self.mu_speed_b));
                    self.mu_coefficient_b *= self.mu_attack - 1.0;
                    if self.mu_vary < threshold {
                        self.mu_coefficient_b += threshold;
                    } else {
                        self.mu_coefficient_b += self.mu_vary;
                    }
                    self.mu_coefficient_b /= self.mu_attack;
                } else {
                    self.mu_coefficient_b *= self.mu_speed_b * self.mu_speed_b - 1.0;
                    self.mu_coefficient_b += 1.0;
                    self.mu_coefficient_b /= self.mu_speed_b * self.mu_speed_b;
                }
                self.mu_new_speed = self.mu_speed_b * (self.mu_speed_b - 1.0);
                self.mu_new_speed = self.mu_new_speed + f64::abs(input_sense * release) + fastest;
                self.mu_speed_b = self.mu_new_speed / self.mu_speed_b;
            }
            if self.flip {
                coefficient = f64::powf(self.mu_coefficient_a, 2.0);
                input_sample_l *= coefficient;
                input_sample_r *= coefficient;
            } else {
                coefficient = f64::powf(self.mu_coefficient_b, 2.0);
                input_sample_l *= coefficient;
                input_sample_r *= coefficient;
            }
            input_sample_l += result_l * result_m;
            input_sample_r += result_r * result_m;
            if output_gain != 1.0 {
                input_sample_l *= output_gain;
                input_sample_r *= output_gain;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
