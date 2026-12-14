//! Melt · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Melt",
    "rsmelt",
    &[
        Parameter::new("Depth", 0.25),
        Parameter::new("Range", 0.75),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct State {
    d_l: Box<[f32]>,
    d_r: Box<[f32]>,
    combine_l: f32,
    combine_r: f32,
    scalefactor_l: f32,
    scalefactor_r: f32,
    min_tap: [i32; 32],
    max_tap: [i32; 32],
    position: [i32; 32],
    step_tap: [i32; 32],
    step_count: i32,
    slow_count: i32,
    gcount: i32,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self::initialize(None)
    }
}

impl State {
    fn initialize(mut old: Option<&mut Self>) -> Self {
        let mut state = Self {
            d_l: crate::buffer(old.as_deref_mut().map(|s| &mut s.d_l), 0.0, 32002),
            d_r: crate::buffer(old.map(|s| &mut s.d_r), 0.0, 32002),
            combine_l: 0.0f32,
            combine_r: 0.0f32,
            scalefactor_l: 0.999f32,
            scalefactor_r: 0.999f32,
            min_tap: [0; 32],
            max_tap: [0; 32],
            position: [0; 32],
            step_tap: [0; 32],
            step_count: 0,
            slow_count: 0,
            gcount: 0,
            noise: crate::noise::Stereo::default(),
        };
        for count in 0i32..31 {
            state.min_tap[count as usize] = 0;
            state.max_tap[count as usize] = 0;
            state.position[count as usize] = 1;
            state.step_tap[count as usize] = 1;
        }
        state
    }
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        *self = Self::initialize(Some(self));
    }
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_depth, control_range, control_output, control_dry_wet] = params;
        let rate_val: f64 = 1.0 / (f64::powf(f64::from(control_depth), 2.0) + 0.001);
        let depth_b = f64::from(control_range) * 139.5 + 2.0;
        let depth_a: f64 = depth_b * (1.0 - f64::from(control_depth));
        let output = f64::from(control_output) * 0.05;
        let wet = f64::from(control_dry_wet);
        let dry: f64 = 1.0 - wet;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut dry_sample_l: f64;
        let mut dry_sample_r: f64;
        self.min_tap[0] = f64::floor(2.0 * depth_a) as i32;
        self.max_tap[0] = f64::floor(2.0 * depth_b) as i32;
        self.min_tap[1] = f64::floor(3.0 * depth_a) as i32;
        self.max_tap[1] = f64::floor(3.0 * depth_b) as i32;
        self.min_tap[2] = f64::floor(5.0 * depth_a) as i32;
        self.max_tap[2] = f64::floor(5.0 * depth_b) as i32;
        self.min_tap[3] = f64::floor(7.0 * depth_a) as i32;
        self.max_tap[3] = f64::floor(7.0 * depth_b) as i32;
        self.min_tap[4] = f64::floor(11.0 * depth_a) as i32;
        self.max_tap[4] = f64::floor(11.0 * depth_b) as i32;
        self.min_tap[5] = f64::floor(13.0 * depth_a) as i32;
        self.max_tap[5] = f64::floor(13.0 * depth_b) as i32;
        self.min_tap[6] = f64::floor(17.0 * depth_a) as i32;
        self.max_tap[6] = f64::floor(17.0 * depth_b) as i32;
        self.min_tap[7] = f64::floor(19.0 * depth_a) as i32;
        self.max_tap[7] = f64::floor(19.0 * depth_b) as i32;
        self.min_tap[8] = f64::floor(23.0 * depth_a) as i32;
        self.max_tap[8] = f64::floor(23.0 * depth_b) as i32;
        self.min_tap[9] = f64::floor(29.0 * depth_a) as i32;
        self.max_tap[9] = f64::floor(29.0 * depth_b) as i32;
        self.min_tap[10] = f64::floor(31.0 * depth_a) as i32;
        self.max_tap[10] = f64::floor(31.0 * depth_b) as i32;
        self.min_tap[11] = f64::floor(37.0 * depth_a) as i32;
        self.max_tap[11] = f64::floor(37.0 * depth_b) as i32;
        self.min_tap[12] = f64::floor(41.0 * depth_a) as i32;
        self.max_tap[12] = f64::floor(41.0 * depth_b) as i32;
        self.min_tap[13] = f64::floor(43.0 * depth_a) as i32;
        self.max_tap[13] = f64::floor(43.0 * depth_b) as i32;
        self.min_tap[14] = f64::floor(47.0 * depth_a) as i32;
        self.max_tap[14] = f64::floor(47.0 * depth_b) as i32;
        self.min_tap[15] = f64::floor(53.0 * depth_a) as i32;
        self.max_tap[15] = f64::floor(53.0 * depth_b) as i32;
        self.min_tap[16] = f64::floor(59.0 * depth_a) as i32;
        self.max_tap[16] = f64::floor(59.0 * depth_b) as i32;
        self.min_tap[17] = f64::floor(61.0 * depth_a) as i32;
        self.max_tap[17] = f64::floor(61.0 * depth_b) as i32;
        self.min_tap[18] = f64::floor(67.0 * depth_a) as i32;
        self.max_tap[18] = f64::floor(67.0 * depth_b) as i32;
        self.min_tap[19] = f64::floor(71.0 * depth_a) as i32;
        self.max_tap[19] = f64::floor(71.0 * depth_b) as i32;
        self.min_tap[20] = f64::floor(73.0 * depth_a) as i32;
        self.max_tap[20] = f64::floor(73.0 * depth_b) as i32;
        self.min_tap[21] = f64::floor(79.0 * depth_a) as i32;
        self.max_tap[21] = f64::floor(79.0 * depth_b) as i32;
        self.min_tap[22] = f64::floor(83.0 * depth_a) as i32;
        self.max_tap[22] = f64::floor(83.0 * depth_b) as i32;
        self.min_tap[23] = f64::floor(89.0 * depth_a) as i32;
        self.max_tap[23] = f64::floor(89.0 * depth_b) as i32;
        self.min_tap[24] = f64::floor(97.0 * depth_a) as i32;
        self.max_tap[24] = f64::floor(97.0 * depth_b) as i32;
        self.min_tap[25] = f64::floor(101.0 * depth_a) as i32;
        self.max_tap[25] = f64::floor(101.0 * depth_b) as i32;
        self.min_tap[26] = f64::floor(103.0 * depth_a) as i32;
        self.max_tap[26] = f64::floor(103.0 * depth_b) as i32;
        self.min_tap[27] = f64::floor(107.0 * depth_a) as i32;
        self.max_tap[27] = f64::floor(107.0 * depth_b) as i32;
        self.min_tap[28] = f64::floor(109.0 * depth_a) as i32;
        self.max_tap[28] = f64::floor(109.0 * depth_b) as i32;
        self.min_tap[29] = f64::floor(113.0 * depth_a) as i32;
        self.max_tap[29] = f64::floor(113.0 * depth_b) as i32;
        self.min_tap[30] = f64::floor(117.0 * depth_a) as i32;
        self.max_tap[30] = f64::floor(117.0 * depth_b) as i32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            dry_sample_l = input_sample_l;
            dry_sample_r = input_sample_r;
            if self.gcount < 0 || self.gcount > 16000 {
                self.gcount = 16000;
            }
            self.d_l[(self.gcount + 16000) as usize] = {
                self.d_l[self.gcount as usize] = input_sample_l as f32;
                self.d_l[self.gcount as usize]
            };
            self.d_r[(self.gcount + 16000) as usize] = {
                self.d_r[self.gcount as usize] = input_sample_r as f32;
                self.d_r[self.gcount as usize]
            };
            if f64::from(self.slow_count) > rate_val || self.slow_count < 0 {
                self.slow_count = 0;
                self.step_count += 1;
                if self.step_count > 29 || self.step_count < 0 {
                    self.step_count = 0;
                }
                self.position[self.step_count as usize] = i32::wrapping_add(
                    self.position[self.step_count as usize],
                    self.step_tap[self.step_count as usize],
                );
                if self.position[self.step_count as usize] < self.min_tap[self.step_count as usize]
                {
                    self.position[self.step_count as usize] =
                        self.min_tap[self.step_count as usize];
                    self.step_tap[self.step_count as usize] = 1;
                }
                if self.position[self.step_count as usize] > self.max_tap[self.step_count as usize]
                {
                    self.position[self.step_count as usize] =
                        self.max_tap[self.step_count as usize];
                    self.step_tap[self.step_count as usize] = -1;
                }
            }
            self.scalefactor_l = (f64::from(self.scalefactor_l) * (0.9999)) as f32;
            self.scalefactor_l = (f64::from(self.scalefactor_l)
                + ((100.0 - f64::abs(f64::from(self.combine_l))) * 1e-06))
                as f32;
            self.combine_l *= self.scalefactor_l;
            self.combine_l -= self.d_l[(self.gcount + self.position[29]) as usize];
            self.combine_l += self.d_l[(self.gcount + self.position[28]) as usize];
            self.combine_l *= self.scalefactor_l;
            self.combine_l -= self.d_l[(self.gcount + self.position[27]) as usize];
            self.combine_l += self.d_l[(self.gcount + self.position[26]) as usize];
            self.combine_l *= self.scalefactor_l;
            self.combine_l -= self.d_l[(self.gcount + self.position[25]) as usize];
            self.combine_l += self.d_l[(self.gcount + self.position[24]) as usize];
            self.combine_l *= self.scalefactor_l;
            self.combine_l -= self.d_l[(self.gcount + self.position[23]) as usize];
            self.combine_l += self.d_l[(self.gcount + self.position[22]) as usize];
            self.combine_l *= self.scalefactor_l;
            self.combine_l -= self.d_l[(self.gcount + self.position[21]) as usize];
            self.combine_l += self.d_l[(self.gcount + self.position[20]) as usize];
            self.combine_l *= self.scalefactor_l;
            self.combine_l -= self.d_l[(self.gcount + self.position[19]) as usize];
            self.combine_l += self.d_l[(self.gcount + self.position[18]) as usize];
            self.combine_l *= self.scalefactor_l;
            self.combine_l -= self.d_l[(self.gcount + self.position[17]) as usize];
            self.combine_l += self.d_l[(self.gcount + self.position[16]) as usize];
            self.combine_l *= self.scalefactor_l;
            self.combine_l -= self.d_l[(self.gcount + self.position[15]) as usize];
            self.combine_l += self.d_l[(self.gcount + self.position[14]) as usize];
            self.combine_l *= self.scalefactor_l;
            self.combine_l -= self.d_l[(self.gcount + self.position[13]) as usize];
            self.combine_l += self.d_l[(self.gcount + self.position[12]) as usize];
            self.combine_l *= self.scalefactor_l;
            self.combine_l -= self.d_l[(self.gcount + self.position[11]) as usize];
            self.combine_l += self.d_l[(self.gcount + self.position[10]) as usize];
            self.combine_l *= self.scalefactor_l;
            self.combine_l -= self.d_l[(self.gcount + self.position[9]) as usize];
            self.combine_l += self.d_l[(self.gcount + self.position[8]) as usize];
            self.combine_l *= self.scalefactor_l;
            self.combine_l -= self.d_l[(self.gcount + self.position[7]) as usize];
            self.combine_l += self.d_l[(self.gcount + self.position[6]) as usize];
            self.combine_l *= self.scalefactor_l;
            self.combine_l -= self.d_l[(self.gcount + self.position[5]) as usize];
            self.combine_l += self.d_l[(self.gcount + self.position[4]) as usize];
            self.combine_l *= self.scalefactor_l;
            self.combine_l -= self.d_l[(self.gcount + self.position[3]) as usize];
            self.combine_l += self.d_l[(self.gcount + self.position[2]) as usize];
            self.combine_l *= self.scalefactor_l;
            self.combine_l -= self.d_l[(self.gcount + self.position[1]) as usize];
            self.combine_l += self.d_l[(self.gcount + self.position[0]) as usize];
            input_sample_l = f64::from(self.combine_l);
            self.scalefactor_r = (f64::from(self.scalefactor_r) * (0.9999)) as f32;
            self.scalefactor_r = (f64::from(self.scalefactor_r)
                + ((100.0 - f64::abs(f64::from(self.combine_r))) * 1e-06))
                as f32;
            self.combine_r *= self.scalefactor_r;
            self.combine_r -= self.d_r[(self.gcount + self.position[29]) as usize];
            self.combine_r += self.d_r[(self.gcount + self.position[28]) as usize];
            self.combine_r *= self.scalefactor_r;
            self.combine_r -= self.d_r[(self.gcount + self.position[27]) as usize];
            self.combine_r += self.d_r[(self.gcount + self.position[26]) as usize];
            self.combine_r *= self.scalefactor_r;
            self.combine_r -= self.d_r[(self.gcount + self.position[25]) as usize];
            self.combine_r += self.d_r[(self.gcount + self.position[24]) as usize];
            self.combine_r *= self.scalefactor_r;
            self.combine_r -= self.d_r[(self.gcount + self.position[23]) as usize];
            self.combine_r += self.d_r[(self.gcount + self.position[22]) as usize];
            self.combine_r *= self.scalefactor_r;
            self.combine_r -= self.d_r[(self.gcount + self.position[21]) as usize];
            self.combine_r += self.d_r[(self.gcount + self.position[20]) as usize];
            self.combine_r *= self.scalefactor_r;
            self.combine_r -= self.d_r[(self.gcount + self.position[19]) as usize];
            self.combine_r += self.d_r[(self.gcount + self.position[18]) as usize];
            self.combine_r *= self.scalefactor_r;
            self.combine_r -= self.d_r[(self.gcount + self.position[17]) as usize];
            self.combine_r += self.d_r[(self.gcount + self.position[16]) as usize];
            self.combine_r *= self.scalefactor_r;
            self.combine_r -= self.d_r[(self.gcount + self.position[15]) as usize];
            self.combine_r += self.d_r[(self.gcount + self.position[14]) as usize];
            self.combine_r *= self.scalefactor_r;
            self.combine_r -= self.d_r[(self.gcount + self.position[13]) as usize];
            self.combine_r += self.d_r[(self.gcount + self.position[12]) as usize];
            self.combine_r *= self.scalefactor_r;
            self.combine_r -= self.d_r[(self.gcount + self.position[11]) as usize];
            self.combine_r += self.d_r[(self.gcount + self.position[10]) as usize];
            self.combine_r *= self.scalefactor_r;
            self.combine_r -= self.d_r[(self.gcount + self.position[9]) as usize];
            self.combine_r += self.d_r[(self.gcount + self.position[8]) as usize];
            self.combine_r *= self.scalefactor_r;
            self.combine_r -= self.d_r[(self.gcount + self.position[7]) as usize];
            self.combine_r += self.d_r[(self.gcount + self.position[6]) as usize];
            self.combine_r *= self.scalefactor_r;
            self.combine_r -= self.d_r[(self.gcount + self.position[5]) as usize];
            self.combine_r += self.d_r[(self.gcount + self.position[4]) as usize];
            self.combine_r *= self.scalefactor_r;
            self.combine_r -= self.d_r[(self.gcount + self.position[3]) as usize];
            self.combine_r += self.d_r[(self.gcount + self.position[2]) as usize];
            self.combine_r *= self.scalefactor_r;
            self.combine_r -= self.d_r[(self.gcount + self.position[1]) as usize];
            self.combine_r += self.d_r[(self.gcount + self.position[0]) as usize];
            input_sample_r = f64::from(self.combine_r);
            self.gcount -= 1;
            self.slow_count += 1;
            if output < 1.0 {
                input_sample_l *= output;
                input_sample_r *= output;
            }
            if wet < 1.0 {
                input_sample_l = dry_sample_l * dry + input_sample_l * wet;
                input_sample_r = dry_sample_r * dry + input_sample_r * wet;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
