//! DeRez · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DeRez",
    "rsderz",
    &[Parameter::new("Rate", 1.0), Parameter::new("Rez", 1.0)],
);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    last_sample_l: f64,
    held_sample_l: f64,
    last_sample_r: f64,
    held_sample_r: f64,
    position: f64,
    increment_a: f64,
    increment_b: f64,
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
        let &[control_rate_val, control_rez] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut target_a = f64::powf(f64::from(control_rate_val), 3.0) + 0.0005;
        if target_a > 1.0 {
            target_a = 1.0;
        }
        let soften: f64 = (1.0 + target_a) / 2.0;
        let target_b = f64::powf(1.0 - f64::from(control_rez), 3.0) / 3.0;
        target_a /= overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = *left_sample;
            let mut input_sample_r: f64 = *right_sample;
            if f64::abs(input_sample_l) < 1.18e-23 && target_b == 0.0 {
                input_sample_l = f64::from(self.noise.left) * 1.18e-17;
            }
            if f64::abs(input_sample_r) < 1.18e-23 && target_b == 0.0 {
                input_sample_r = f64::from(self.noise.right) * 1.18e-17;
            }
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
            let mut offset: f64;
            if self.increment_b > 0.0005 {
                if input_sample_l > 0.0 {
                    offset = input_sample_l;
                    while offset > 0.0 {
                        offset -= self.increment_b;
                    }
                    input_sample_l -= offset;
                }
                if input_sample_r > 0.0 {
                    offset = input_sample_r;
                    while offset > 0.0 {
                        offset -= self.increment_b;
                    }
                    input_sample_r -= offset;
                }
                if input_sample_l < 0.0 {
                    offset = input_sample_l;
                    while offset < 0.0 {
                        offset += self.increment_b;
                    }
                    input_sample_l -= offset;
                }
                if input_sample_r < 0.0 {
                    offset = input_sample_r;
                    while offset < 0.0 {
                        offset += self.increment_b;
                    }
                    input_sample_r -= offset;
                }
                input_sample_l *= 1.0 - self.increment_b;
                input_sample_r *= 1.0 - self.increment_b;
            }
            self.last_sample_l = dry_sample_l;
            self.last_sample_r = dry_sample_r;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
