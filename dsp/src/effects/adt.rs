//! ADT · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ADT",
    "rsaadt",
    &[
        Parameter::new("Headrm", 0.5).linear(0.0, 2.0),
        Parameter::new("A Delay", 0.5),
        Parameter::new("A Level", 0.5).linear(-1.0, 1.0),
        Parameter::new("B Delay", 0.5),
        Parameter::new("B Level", 0.5).linear(-1.0, 1.0),
        Parameter::new("Output", 0.5).linear(0.0, 2.0),
    ],
);

#[derive(Debug)]
struct State {
    p_l: Box<[f64]>,
    p_r: Box<[f64]>,
    gcount: i32,
    offset_a: f64,
    offset_b: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        Self {
            p_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.p_l), 0.0, 10000),
            p_r: crate::buffer(old.map(|s| &mut s.p_r), 0.0, 10000),
            gcount: 0,
            offset_a: 9001.0,
            offset_b: 9001.0,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_headrm, control_a_delay, control_a_level, control_b_delay, control_b_level, control_output] =
            params;
        let gain = f64::from(control_headrm) * 1.272;
        let target_a = f64::powf(f64::from(control_a_delay), 4.0) * 4790.0;
        let mut fraction_a: f64;
        let mut minus_a: f64;
        let intensity_a = f64::from(control_a_level) - 0.5;
        let target_b = f64::powf(f64::from(control_b_delay), 4.0) * 4790.0;
        let mut fraction_b: f64;
        let mut minus_b: f64;
        let intensity_b = f64::from(control_b_level) - 0.5;
        let output = f64::from(control_output) * 2.0;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if f64::abs(self.offset_a - target_a) > 1000.0 {
                self.offset_a = target_a;
            }
            self.offset_a = (self.offset_a * 999.0 + target_a) / 1000.0;
            fraction_a = self.offset_a - f64::floor(self.offset_a);
            minus_a = 1.0 - fraction_a;
            if f64::abs(self.offset_b - target_b) > 1000.0 {
                self.offset_b = target_b;
            }
            self.offset_b = (self.offset_b * 999.0 + target_b) / 1000.0;
            fraction_b = self.offset_b - f64::floor(self.offset_b);
            minus_b = 1.0 - fraction_b;
            if gain > 0.0 {
                input_sample_l /= gain;
                input_sample_r /= gain;
            }
            input_sample_l = input_sample_l.clamp(-1.2533141373155, 1.2533141373155);
            input_sample_r = input_sample_r.clamp(-1.2533141373155, 1.2533141373155);
            input_sample_l = f64::sin(input_sample_l * f64::abs(input_sample_l))
                / (if f64::abs(input_sample_l) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_l)
                });
            input_sample_r = f64::sin(input_sample_r * f64::abs(input_sample_r))
                / (if f64::abs(input_sample_r) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_r)
                });
            if self.gcount < 1 || self.gcount > 4800 {
                self.gcount = 4800;
            }
            let mut count: i32 = self.gcount;
            let mut total_l: f64 = 0.0;
            let mut total_r: f64 = 0.0;
            let mut temp_l: f64;
            let mut temp_r: f64;
            self.p_l[(count + 4800) as usize] = {
                self.p_l[count as usize] = input_sample_l;
                self.p_l[count as usize]
            };
            self.p_r[(count + 4800) as usize] = {
                self.p_r[count as usize] = input_sample_r;
                self.p_r[count as usize]
            };
            if intensity_a != 0.0 {
                count = (f64::from(self.gcount) + f64::floor(self.offset_a)) as i32;
                temp_l = self.p_l[count as usize] * minus_a;
                temp_l += self.p_l[(count + 1) as usize];
                temp_l += self.p_l[(count + 2) as usize] * fraction_a;
                temp_l -= (self.p_l[count as usize]
                    - self.p_l[(count + 1) as usize]
                    - (self.p_l[(count + 1) as usize] - self.p_l[(count + 2) as usize]))
                    / 50.0;
                total_l += temp_l * intensity_a;
                temp_r = self.p_r[count as usize] * minus_a;
                temp_r += self.p_r[(count + 1) as usize];
                temp_r += self.p_r[(count + 2) as usize] * fraction_a;
                temp_r -= (self.p_r[count as usize]
                    - self.p_r[(count + 1) as usize]
                    - (self.p_r[(count + 1) as usize] - self.p_r[(count + 2) as usize]))
                    / 50.0;
                total_r += temp_r * intensity_a;
            }
            if intensity_b != 0.0 {
                count = (f64::from(self.gcount) + f64::floor(self.offset_b)) as i32;
                temp_l = self.p_l[count as usize] * minus_b;
                temp_l += self.p_l[(count + 1) as usize];
                temp_l += self.p_l[(count + 2) as usize] * fraction_b;
                temp_l -= (self.p_l[count as usize]
                    - self.p_l[(count + 1) as usize]
                    - (self.p_l[(count + 1) as usize] - self.p_l[(count + 2) as usize]))
                    / 50.0;
                total_l += temp_l * intensity_b;
                temp_r = self.p_r[count as usize] * minus_b;
                temp_r += self.p_r[(count + 1) as usize];
                temp_r += self.p_r[(count + 2) as usize] * fraction_b;
                temp_r -= (self.p_r[count as usize]
                    - self.p_r[(count + 1) as usize]
                    - (self.p_r[(count + 1) as usize] - self.p_r[(count + 2) as usize]))
                    / 50.0;
                total_r += temp_r * intensity_b;
            }
            self.gcount -= 1;
            input_sample_l += total_l;
            input_sample_r += total_r;
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l);
            input_sample_r = f64::asin(input_sample_r);
            input_sample_l *= gain;
            input_sample_r *= gain;
            if output < 1.0 {
                input_sample_l *= output;
                input_sample_r *= output;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
