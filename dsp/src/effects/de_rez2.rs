//! DeRez2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DeRez2",
    "rseerz",
    &[
        Parameter::new("Rate", 1.0),
        Parameter::new("Rez", 1.0),
        Parameter::new("Hard", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    last_sample_l: f64,
    held_sample_l: f64,
    last_dry_sample_l: f64,
    last_output_sample_l: f64,
    last_sample_r: f64,
    held_sample_r: f64,
    last_dry_sample_r: f64,
    last_output_sample_r: f64,
    position: f64,
    increment_a: f64,
    increment_b: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_rate_val, control_rez, control_hard, control_dry_wet] = params;
        let mut target_a = f64::powf(f64::from(control_rate_val), 3.0) + 0.0005;
        if target_a > 1.0 {
            target_a = 1.0;
        }
        let soften: f64 = (1.0 + target_a) / 2.0;
        let target_b = f64::powf(1.0 - f64::from(control_rez), 3.0) / 3.0;
        let hard = f64::from(control_hard);
        let wet = f64::from(control_dry_wet);
        let overallscale = crate::math::scale(sample_rate);
        target_a /= overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.increment_a = (self.increment_a * 999.0 + target_a) / 1000.0;
            self.increment_b = (self.increment_b * 999.0 + target_b) / 1000.0;
            self.position += self.increment_a;
            let mut output_sample_l: f64 = self.held_sample_l;
            let mut output_sample_r: f64 = self.held_sample_r;
            if self.position > 1.0 {
                self.position -= 1.0;
                self.held_sample_l =
                    self.last_sample_l * self.position + input_sample_l * (1.0 - self.position);
                output_sample_l = output_sample_l * (1.0 - soften) + self.held_sample_l * soften;
                self.held_sample_r =
                    self.last_sample_r * self.position + input_sample_r * (1.0 - self.position);
                output_sample_r = output_sample_r * (1.0 - soften) + self.held_sample_r * soften;
            }
            input_sample_l = output_sample_l;
            input_sample_r = output_sample_r;
            let mut temp_l: f64;
            let mut temp_r: f64;
            if input_sample_l != self.last_output_sample_l {
                temp_l = input_sample_l;
                input_sample_l = input_sample_l * hard + self.last_dry_sample_l * (1.0 - hard);
                self.last_output_sample_l = temp_l;
            } else {
                self.last_output_sample_l = input_sample_l;
            }
            if input_sample_r != self.last_output_sample_r {
                temp_r = input_sample_r;
                input_sample_r = input_sample_r * hard + self.last_dry_sample_r * (1.0 - hard);
                self.last_output_sample_r = temp_r;
            } else {
                self.last_output_sample_r = input_sample_r;
            }
            self.last_dry_sample_l = dry_sample_l;
            self.last_dry_sample_r = dry_sample_r;
            temp_l = input_sample_l;
            temp_r = input_sample_r;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            if input_sample_l > 0.0 {
                input_sample_l = f64::ln(1.0 + 255.0 * f64::abs(input_sample_l)) / f64::ln(256.0);
            }
            if input_sample_l < 0.0 {
                input_sample_l = -f64::ln(1.0 + 255.0 * f64::abs(input_sample_l)) / f64::ln(256.0);
            }
            if input_sample_r > 0.0 {
                input_sample_r = f64::ln(1.0 + 255.0 * f64::abs(input_sample_r)) / f64::ln(256.0);
            }
            if input_sample_r < 0.0 {
                input_sample_r = -f64::ln(1.0 + 255.0 * f64::abs(input_sample_r)) / f64::ln(256.0);
            }
            input_sample_l = temp_l * hard + input_sample_l * (1.0 - hard);
            input_sample_r = temp_r * hard + input_sample_r * (1.0 - hard);

            if self.increment_b > 0.0005 {
                if input_sample_l > 0.0 {
                    temp_l = input_sample_l;
                    while temp_l > 0.0 {
                        temp_l -= self.increment_b;
                    }
                    input_sample_l -= temp_l;
                }
                if input_sample_r > 0.0 {
                    temp_r = input_sample_r;
                    while temp_r > 0.0 {
                        temp_r -= self.increment_b;
                    }
                    input_sample_r -= temp_r;
                }
                if input_sample_l < 0.0 {
                    temp_l = input_sample_l;
                    while temp_l < 0.0 {
                        temp_l += self.increment_b;
                    }
                    input_sample_l -= temp_l;
                }
                if input_sample_r < 0.0 {
                    temp_r = input_sample_r;
                    while temp_r < 0.0 {
                        temp_r += self.increment_b;
                    }
                    input_sample_r -= temp_r;
                }
                input_sample_l *= 1.0 - self.increment_b;
                input_sample_r *= 1.0 - self.increment_b;
            }
            temp_l = input_sample_l;
            temp_r = input_sample_r;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            if input_sample_l > 0.0 {
                input_sample_l = (f64::powf(256.0, f64::abs(input_sample_l)) - 1.0) / 255.0;
            }
            if input_sample_l < 0.0 {
                input_sample_l = -(f64::powf(256.0, f64::abs(input_sample_l)) - 1.0) / 255.0;
            }
            if input_sample_r > 0.0 {
                input_sample_r = (f64::powf(256.0, f64::abs(input_sample_r)) - 1.0) / 255.0;
            }
            if input_sample_r < 0.0 {
                input_sample_r = -(f64::powf(256.0, f64::abs(input_sample_r)) - 1.0) / 255.0;
            }
            input_sample_l = temp_l * hard + input_sample_l * (1.0 - hard);
            input_sample_r = temp_r * hard + input_sample_r * (1.0 - hard);
            if wet != 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            self.last_sample_l = dry_sample_l;
            self.last_sample_r = dry_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
