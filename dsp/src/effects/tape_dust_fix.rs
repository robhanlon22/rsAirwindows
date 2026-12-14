//! TapeDustFix · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TapeDustFix",
    "rstduf",
    &[Parameter::new("Dust", 0.0), Parameter::new("Dry/Wet", 1.0)],
);

#[derive(Debug, Default)]
struct State {
    b_l: [f64; 11],
    f_l: [f64; 11],
    b_r: [f64; 11],
    f_r: [f64; 11],
    fp_flip: bool,
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_dust, control_dry_wet] = params;
        let r_range = f64::powf(f64::from(control_dust), 2.0) * 5.0;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let dry_sample_l: f64 = input_sample_l;
            let dry_sample_r: f64 = input_sample_r;
            self.b_l[10] = self.b_l[9];
            self.b_l[9] = self.b_l[8];
            self.b_l[8] = self.b_l[7];
            self.b_l[7] = self.b_l[6];
            self.b_l[6] = self.b_l[5];
            self.b_l[5] = self.b_l[4];
            self.b_l[4] = self.b_l[3];
            self.b_l[3] = self.b_l[2];
            self.b_l[2] = self.b_l[1];
            self.b_l[1] = self.b_l[0];
            self.b_l[0] = input_sample_l;
            self.b_r[10] = self.b_r[9];
            self.b_r[9] = self.b_r[8];
            self.b_r[8] = self.b_r[7];
            self.b_r[7] = self.b_r[6];
            self.b_r[6] = self.b_r[5];
            self.b_r[5] = self.b_r[4];
            self.b_r[4] = self.b_r[3];
            self.b_r[3] = self.b_r[2];
            self.b_r[2] = self.b_r[1];
            self.b_r[1] = self.b_r[0];
            self.b_r[0] = input_sample_r;
            input_sample_l = f64::from(self.noise.left) / crate::noise::UINT_MAX;
            input_sample_r = f64::from(self.noise.right) / crate::noise::UINT_MAX;
            let r_depth_l: f64 = input_sample_l * r_range + r_range * 0.4 + 1.0;
            let r_depth_r: f64 = input_sample_r * r_range + r_range * 0.4 + 1.0;
            input_sample_l *= (1.0 - f64::abs(self.b_l[0] - self.b_l[1])) * r_range * 0.002;
            input_sample_r *= (1.0 - f64::abs(self.b_r[0] - self.b_r[1])) * r_range * 0.002;
            if self.fp_flip {
                input_sample_l = -input_sample_l;
                input_sample_r = -input_sample_r;
            }
            self.fp_flip = !self.fp_flip;
            let mut gain_l: f64 = r_depth_l;
            let mut gain_r: f64 = r_depth_r;
            {
                let mut count: i32 = 0;
                while count < 9 {
                    if gain_l > 1.0 {
                        self.f_l[count as usize] = 1.0;
                        gain_l -= 1.0;
                    } else {
                        self.f_l[count as usize] = gain_l;
                        gain_l = 0.0;
                    }
                    self.f_l[count as usize] /= r_depth_l;
                    if gain_r > 1.0 {
                        self.f_r[count as usize] = 1.0;
                        gain_r -= 1.0;
                    } else {
                        self.f_r[count as usize] = gain_r;
                        gain_r = 0.0;
                    }
                    self.f_r[count as usize] /= r_depth_r;
                    input_sample_l += self.b_l[count as usize] * self.f_l[count as usize];
                    input_sample_r += self.b_r[count as usize] * self.f_r[count as usize];
                    count += 1;
                }
            }
            if wet < 1.0 {
                input_sample_l = input_sample_l * wet + dry_sample_l * (1.0 - wet);
                input_sample_r = input_sample_r * wet + dry_sample_r * (1.0 - wet);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
    }
}
