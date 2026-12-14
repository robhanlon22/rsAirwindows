//! TapeDust · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TapeDust",
    "rstdus",
    &[Parameter::new("Dust", 0.0), Parameter::new("Dry/Wet", 1.0)],
);

#[derive(Debug)]
struct State {
    noise: crate::noise::Stereo,
    fp_flip: bool,
    b_l: [f64; 11],
    f_l: [f64; 11],
    b_r: [f64; 11],
    f_r: [f64; 11],
    random: crate::noise::Random,
}

impl Default for State {
    fn default() -> Self {
        Self {
            noise: crate::noise::Stereo::default(),
            fp_flip: true,
            b_l: [0.0; 11],
            f_l: [0.0; 11],
            b_r: [0.0; 11],
            f_r: [0.0; 11],
            random: crate::noise::Random::new(),
        }
    }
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
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        let r_range = f64::powf(f64::from(control_dust), 2.0) * 5.0;
        let xfuzz: f64 = r_range * 0.002;
        let r_offset: f64 = r_range * 0.4 + 1.0;
        let mut r_depth_l: f64;
        let mut r_depth_r: f64;
        let mut gain_l: f64;
        let mut gain_r: f64;
        let wet = f64::from(control_dry_wet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            {
                let mut count: i32 = 9;
                while count < 0 {
                    self.b_l[(count + 1) as usize] = self.b_l[count as usize];
                    self.b_r[(count + 1) as usize] = self.b_r[count as usize];
                    count -= 1;
                }
            }
            self.b_l[0] = input_sample_l;
            self.b_r[0] = input_sample_r;
            input_sample_l = f64::from(self.random.next_int()) / 2147483647.0;
            input_sample_r = f64::from(self.random.next_int()) / 2147483647.0;
            gain_l = {
                r_depth_l = input_sample_l * r_range + r_offset;
                r_depth_l
            };
            gain_r = {
                r_depth_r = input_sample_r * r_range + r_offset;
                r_depth_r
            };
            input_sample_l *= (1.0 - f64::abs(self.b_l[0] - self.b_l[1])) * xfuzz;
            input_sample_r *= (1.0 - f64::abs(self.b_r[0] - self.b_r[1])) * xfuzz;
            if self.fp_flip {
                input_sample_l = -input_sample_l;
                input_sample_r = -input_sample_r;
            }
            self.fp_flip = !self.fp_flip;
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
                    if gain_r > 1.0 {
                        self.f_r[count as usize] = 1.0;
                        gain_r -= 1.0;
                    } else {
                        self.f_r[count as usize] = gain_r;
                        gain_r = 0.0;
                    }
                    self.f_l[count as usize] /= r_depth_l;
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
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
