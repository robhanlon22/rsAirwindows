//! ClipSoftly · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("ClipSoftly", "rscsof", &[]).with_latency(1);

#[derive(Debug, Default)]
struct State {
    last_sample_l: f64,
    intermediate_l: [f64; 16],
    last_sample_r: f64,
    intermediate_r: [f64; 16],
    noise: crate::noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let overallscale = crate::math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale) as i32;
        spacing = spacing.clamp(1, 16);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut soft_speed = f64::abs(input_sample_l);
            if soft_speed < 1.0 {
                soft_speed = 1.0;
            } else {
                soft_speed = 1.0 / soft_speed;
            }
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l) * 0.9549925859;
            input_sample_l = input_sample_l * soft_speed + self.last_sample_l * (1.0 - soft_speed);
            soft_speed = f64::abs(input_sample_r);
            if soft_speed < 1.0 {
                soft_speed = 1.0;
            } else {
                soft_speed = 1.0 / soft_speed;
            }
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r) * 0.9549925859;
            input_sample_r = input_sample_r * soft_speed + self.last_sample_r * (1.0 - soft_speed);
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
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
