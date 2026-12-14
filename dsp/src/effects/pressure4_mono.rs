//! Pressure4Mono · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<State, _>(
    "Pressure4Mono",
    "rsprsm",
    &[
        Parameter::new("Pressure", 0.0),
        Parameter::new("Speed", 0.2),
        Parameter::new("Mewiness", 1.0).linear(-1.0, 1.0),
        Parameter::new("Output Gain", 1.0),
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
    fpd: u32,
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
            fpd: 123456789,
            flip: false,
        }
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_pressure, control_speed, control_mewiness, control_output_gain] = params;
        let overallscale = crate::math::scale(sample_rate);
        let threshold: f64 = 1.0 - f64::from(control_pressure) * 0.95;
        let mu_makeup_gain: f64 = 1.0 / threshold;
        let mut release = f64::powf(1.28 - f64::from(control_speed), 5.0) * 32768.0;
        release /= overallscale;
        let fastest = f64::sqrt(release);
        let mut bridgerectifier: f64;
        let mut coefficient: f64;
        let mut mewiness: f64 = f64::from((-1.0 + f64::from(control_mewiness) * 2.0) as f32);
        let output_gain = f64::from(control_output_gain);
        let unmewiness: f64;
        let positivemu: bool;
        if mewiness >= 0.0 {
            positivemu = true;
            unmewiness = 1.0 - mewiness;
        } else {
            positivemu = false;
            mewiness = -mewiness;
            unmewiness = 1.0 - mewiness;
        }
        let mut input_sample: f64;
        for (left_sample, _right_sample) in left.iter_mut().zip(right) {
            input_sample = crate::noise::denormal(*left_sample, self.fpd);
            input_sample *= mu_makeup_gain;
            if self.flip {
                if f64::abs(input_sample) > threshold {
                    self.mu_vary = threshold / f64::abs(input_sample);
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
                self.mu_new_speed = self.mu_new_speed + f64::abs(input_sample * release) + fastest;
                self.mu_speed_a = self.mu_new_speed / self.mu_speed_a;
            } else {
                if f64::abs(input_sample) > threshold {
                    self.mu_vary = threshold / f64::abs(input_sample);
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
                self.mu_new_speed = self.mu_new_speed + f64::abs(input_sample * release) + fastest;
                self.mu_speed_b = self.mu_new_speed / self.mu_speed_b;
            }
            if self.flip {
                if positivemu {
                    coefficient = f64::powf(self.mu_coefficient_a, 2.0);
                } else {
                    coefficient = f64::sqrt(self.mu_coefficient_a);
                }
                coefficient = coefficient * mewiness + self.mu_coefficient_a * unmewiness;
                input_sample *= coefficient;
            } else {
                if positivemu {
                    coefficient = f64::powf(self.mu_coefficient_b, 2.0);
                } else {
                    coefficient = f64::sqrt(self.mu_coefficient_b);
                }
                coefficient = coefficient * mewiness + self.mu_coefficient_b * unmewiness;
                input_sample *= coefficient;
            }
            if output_gain != 1.0 {
                input_sample *= output_gain;
            }
            bridgerectifier = f64::abs(input_sample);
            if bridgerectifier > 1.57079633 {
                bridgerectifier = 1.0;
            } else {
                bridgerectifier = f64::sin(bridgerectifier);
            }
            if input_sample > 0.0 {
                input_sample = bridgerectifier;
            } else {
                input_sample = -bridgerectifier;
            }
            self.flip = !self.flip;

            let expon: i32 = crate::noise::exponent(f64::from(input_sample as f32));
            crate::noise::xorshift(&mut self.fpd);
            input_sample += (f64::from(self.fpd) - 2147483647.0)
                * 5.5e-36
                * f64::powf(2.0, f64::from(expon + 62));
            *left_sample = input_sample;
        }
    }
}
