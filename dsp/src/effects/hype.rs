//! Hype · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("Hype", "rshype", &[]);

#[derive(Debug, Default)]
struct State {
    soft_l: [f64; 11],
    soft_r: [f64; 11],
    cycle_end: i32,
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
        self.cycle_end = f64::floor(overallscale) as i32;
        if self.cycle_end < 1 {
            self.cycle_end = 1;
        }
        if self.cycle_end == 3 {
            self.cycle_end = 4;
        }
        if self.cycle_end > 4 {
            self.cycle_end = 4;
        }
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if self.cycle_end == 4 {
                self.soft_l[8] = self.soft_l[7];
                self.soft_l[7] = self.soft_l[6];
                self.soft_l[6] = self.soft_l[5];
                self.soft_l[5] = self.soft_l[4];
                self.soft_l[4] = self.soft_l[3];
                self.soft_l[3] = self.soft_l[2];
                self.soft_l[2] = self.soft_l[1];
                self.soft_l[1] = self.soft_l[0];
                self.soft_l[0] = input_sample_l;
                self.soft_r[8] = self.soft_r[7];
                self.soft_r[7] = self.soft_r[6];
                self.soft_r[6] = self.soft_r[5];
                self.soft_r[5] = self.soft_r[4];
                self.soft_r[4] = self.soft_r[3];
                self.soft_r[3] = self.soft_r[2];
                self.soft_r[2] = self.soft_r[1];
                self.soft_r[1] = self.soft_r[0];
                self.soft_r[0] = input_sample_r;
            }
            if self.cycle_end == 2 {
                self.soft_l[8] = self.soft_l[6];
                self.soft_l[6] = self.soft_l[4];
                self.soft_l[4] = self.soft_l[2];
                self.soft_l[2] = self.soft_l[0];
                self.soft_l[0] = input_sample_l;
                self.soft_r[8] = self.soft_r[6];
                self.soft_r[6] = self.soft_r[4];
                self.soft_r[4] = self.soft_r[2];
                self.soft_r[2] = self.soft_r[0];
                self.soft_r[0] = input_sample_r;
            }
            if self.cycle_end == 1 {
                self.soft_l[8] = self.soft_l[4];
                self.soft_l[4] = self.soft_l[0];
                self.soft_l[0] = input_sample_l;
                self.soft_r[8] = self.soft_r[4];
                self.soft_r[4] = self.soft_r[0];
                self.soft_r[0] = input_sample_r;
            }
            self.soft_l[9] = self.soft_l[0] - self.soft_l[4] - (self.soft_l[4] - self.soft_l[8]);
            self.soft_l[9] = self.soft_l[9].clamp(-1.57079633, 1.57079633);
            input_sample_l = self.soft_l[8] + f64::sin(self.soft_l[9]) * 0.61803398;
            self.soft_r[9] = self.soft_r[0] - self.soft_r[4] - (self.soft_r[4] - self.soft_r[8]);
            self.soft_r[9] = self.soft_r[9].clamp(-1.57079633, 1.57079633);
            input_sample_r = self.soft_r[8] + f64::sin(self.soft_r[9]) * 0.61803398;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
