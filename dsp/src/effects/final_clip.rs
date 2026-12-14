//! FinalClip · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("FinalClip", "rsfncp", &[]).with_latency(1);

#[derive(Debug, Default)]
struct State {
    last_sample_l: f64,
    intermediate_l: [f64; 16],
    was_pos_clip_l: bool,
    was_neg_clip_l: bool,
    last_sample_r: f64,
    intermediate_r: [f64; 16],
    was_pos_clip_r: bool,
    was_neg_clip_r: bool,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if precision.is_single() {
            return self.render_single(sample_rate, params, left, right);
        }
        let overallscale = crate::math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale) as i32;
        spacing = spacing.clamp(1, 16);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = *left_sample;
            let mut input_sample_r: f64 = *right_sample;
            input_sample_l = input_sample_l.clamp(-4.0, 4.0);
            if input_sample_l - self.last_sample_l > 0.618033988749894 {
                input_sample_l = self.last_sample_l + 0.618033988749894;
            }
            if input_sample_l - self.last_sample_l < -0.618033988749894 {
                input_sample_l = self.last_sample_l - 0.618033988749894;
            }
            if self.was_pos_clip_l {
                if input_sample_l < self.last_sample_l {
                    self.last_sample_l = 1.0 + input_sample_l * 0.381966011250105;
                } else {
                    self.last_sample_l = 0.618033988749894 + self.last_sample_l * 0.618033988749894;
                }
            }
            self.was_pos_clip_l = false;
            if input_sample_l > 1.618033988749894 {
                self.was_pos_clip_l = true;
                input_sample_l = 1.0 + self.last_sample_l * 0.381966011250105;
            }
            if self.was_neg_clip_l {
                if input_sample_l > self.last_sample_l {
                    self.last_sample_l = -1.0 + input_sample_l * 0.381966011250105;
                } else {
                    self.last_sample_l =
                        -0.618033988749894 + self.last_sample_l * 0.618033988749894;
                }
            }
            self.was_neg_clip_l = false;
            if input_sample_l < -1.618033988749894 {
                self.was_neg_clip_l = true;
                input_sample_l = -1.0 + self.last_sample_l * 0.381966011250105;
            }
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
            input_sample_r = input_sample_r.clamp(-4.0, 4.0);
            if input_sample_r - self.last_sample_r > 0.618033988749894 {
                input_sample_r = self.last_sample_r + 0.618033988749894;
            }
            if input_sample_r - self.last_sample_r < -0.618033988749894 {
                input_sample_r = self.last_sample_r - 0.618033988749894;
            }
            if self.was_pos_clip_r {
                if input_sample_r < self.last_sample_r {
                    self.last_sample_r = 1.0 + input_sample_r * 0.381966011250105;
                } else {
                    self.last_sample_r = 0.618033988749894 + self.last_sample_r * 0.618033988749894;
                }
            }
            self.was_pos_clip_r = false;
            if input_sample_r > 1.618033988749894 {
                self.was_pos_clip_r = true;
                input_sample_r = 1.0 + self.last_sample_r * 0.381966011250105;
            }
            if self.was_neg_clip_r {
                if input_sample_r > self.last_sample_r {
                    self.last_sample_r = -1.0 + input_sample_r * 0.381966011250105;
                } else {
                    self.last_sample_r =
                        -0.618033988749894 + self.last_sample_r * 0.618033988749894;
                }
            }
            self.was_neg_clip_r = false;
            if input_sample_r < -1.618033988749894 {
                self.was_neg_clip_r = true;
                input_sample_r = -1.0 + self.last_sample_r * 0.381966011250105;
            }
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
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
// This processor has distinct arithmetic in the original float path.
impl State {
    fn render_single(
        &mut self,
        sample_rate: f64,
        _params: &[f32],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let overallscale = crate::math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale) as i32;
        spacing = spacing.clamp(1, 16);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f32 = *left_sample as f32;
            let mut input_sample_r: f32 = *right_sample as f32;
            if f64::from(input_sample_l) > 4.0 {
                input_sample_l = 4.0f32;
            }
            if f64::from(input_sample_l) < -4.0 {
                input_sample_l = -4.0f32;
            }
            if f64::from(input_sample_l) - self.last_sample_l > 0.618033988749894 {
                input_sample_l = (self.last_sample_l + 0.618033988749894) as f32;
            }
            if f64::from(input_sample_l) - self.last_sample_l < -0.618033988749894 {
                input_sample_l = (self.last_sample_l - 0.618033988749894) as f32;
            }
            if self.was_pos_clip_l {
                if f64::from(input_sample_l) < self.last_sample_l {
                    self.last_sample_l = 1.0 + f64::from(input_sample_l) * 0.381966011250105;
                } else {
                    self.last_sample_l = 0.618033988749894 + self.last_sample_l * 0.618033988749894;
                }
            }
            self.was_pos_clip_l = false;
            if f64::from(input_sample_l) > 1.618033988749894 {
                self.was_pos_clip_l = true;
                input_sample_l = (1.0 + self.last_sample_l * 0.381966011250105) as f32;
            }
            if self.was_neg_clip_l {
                if f64::from(input_sample_l) > self.last_sample_l {
                    self.last_sample_l = -1.0 + f64::from(input_sample_l) * 0.381966011250105;
                } else {
                    self.last_sample_l =
                        -0.618033988749894 + self.last_sample_l * 0.618033988749894;
                }
            }
            self.was_neg_clip_l = false;
            if f64::from(input_sample_l) < -1.618033988749894 {
                self.was_neg_clip_l = true;
                input_sample_l = (-1.0 + self.last_sample_l * 0.381966011250105) as f32;
            }
            self.intermediate_l[spacing as usize] = f64::from(input_sample_l);
            input_sample_l = self.last_sample_l as f32;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_l[(x - 1) as usize] = self.intermediate_l[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_l = self.intermediate_l[0];
            if f64::from(input_sample_r) > 4.0 {
                input_sample_r = 4.0f32;
            }
            if f64::from(input_sample_r) < -4.0 {
                input_sample_r = -4.0f32;
            }
            if f64::from(input_sample_r) - self.last_sample_r > 0.618033988749894 {
                input_sample_r = (self.last_sample_r + 0.618033988749894) as f32;
            }
            if f64::from(input_sample_r) - self.last_sample_r < -0.618033988749894 {
                input_sample_r = (self.last_sample_r - 0.618033988749894) as f32;
            }
            if self.was_pos_clip_r {
                if f64::from(input_sample_r) < self.last_sample_r {
                    self.last_sample_r = 1.0 + f64::from(input_sample_r) * 0.381966011250105;
                } else {
                    self.last_sample_r = 0.618033988749894 + self.last_sample_r * 0.618033988749894;
                }
            }
            self.was_pos_clip_r = false;
            if f64::from(input_sample_r) > 1.618033988749894 {
                self.was_pos_clip_r = true;
                input_sample_r = (1.0 + self.last_sample_r * 0.381966011250105) as f32;
            }
            if self.was_neg_clip_r {
                if f64::from(input_sample_r) > self.last_sample_r {
                    self.last_sample_r = -1.0 + f64::from(input_sample_r) * 0.381966011250105;
                } else {
                    self.last_sample_r =
                        -0.618033988749894 + self.last_sample_r * 0.618033988749894;
                }
            }
            self.was_neg_clip_r = false;
            if f64::from(input_sample_r) < -1.618033988749894 {
                self.was_neg_clip_r = true;
                input_sample_r = (-1.0 + self.last_sample_r * 0.381966011250105) as f32;
            }
            self.intermediate_r[spacing as usize] = f64::from(input_sample_r);
            input_sample_r = self.last_sample_r as f32;
            {
                let mut x: i32 = spacing;
                while x > 0 {
                    self.intermediate_r[(x - 1) as usize] = self.intermediate_r[x as usize];
                    x -= 1;
                }
            }
            self.last_sample_r = self.intermediate_r[0];
            *left_sample = f64::from(input_sample_l);
            *right_sample = f64::from(input_sample_r);
        }
    }
}
