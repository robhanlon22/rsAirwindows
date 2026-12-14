//! ClipOnly3 · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("ClipOnly3", "rsclo3", &[]).with_latency(1);

#[derive(Debug)]
struct State {
    last_sample_l: f64,
    intermediate_l: [f64; 18],
    slew_l: [f64; 34],
    was_pos_clip_l: bool,
    was_neg_clip_l: bool,
    last_sample_r: f64,
    intermediate_r: [f64; 18],
    slew_r: [f64; 34],
    was_pos_clip_r: bool,
    was_neg_clip_r: bool,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            last_sample_l: 0.0,
            intermediate_l: [0.0; 18],
            slew_l: [0.0; 34],
            was_pos_clip_l: false,
            was_neg_clip_l: false,
            last_sample_r: 0.0,
            intermediate_r: [0.0; 18],
            slew_r: [0.0; 34],
            was_pos_clip_r: false,
            was_neg_clip_r: false,
            noise: crate::noise::Stereo::default(),
        }
    }
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let overallscale = crate::math::scale(sample_rate);
        let mut spacing: i32 = f64::floor(overallscale) as i32;
        spacing = spacing.clamp(1, 16);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mut input_sample_l: f64 = *left_sample;
            let mut input_sample_r: f64 = *right_sample;
            let mut noise: f64 = 1.0 - f64::from(self.noise.left) / crate::noise::UINT_MAX * 0.076;
            if self.was_pos_clip_l {
                if input_sample_l < self.last_sample_l {
                    self.last_sample_l = 0.9085097 * noise + input_sample_l * (1.0 - noise);
                } else {
                    self.last_sample_l = 0.94;
                }
            }
            self.was_pos_clip_l = false;
            if input_sample_l > 0.9085097 {
                self.was_pos_clip_l = true;
                input_sample_l = 0.9085097 * noise + self.last_sample_l * (1.0 - noise);
            }
            if self.was_neg_clip_l {
                if input_sample_l > self.last_sample_l {
                    self.last_sample_l = -0.9085097 * noise + input_sample_l * (1.0 - noise);
                } else {
                    self.last_sample_l = -0.94;
                }
            }
            self.was_neg_clip_l = false;
            if input_sample_l < -0.9085097 {
                self.was_neg_clip_l = true;
                input_sample_l = -0.9085097 * noise + self.last_sample_l * (1.0 - noise);
            }
            self.slew_l[i32::wrapping_mul(spacing, 2) as usize] =
                f64::abs(self.last_sample_l - input_sample_l);
            {
                let mut x: i32 = i32::wrapping_mul(spacing, 2);
                while x > 0 {
                    self.slew_l[(x - 1) as usize] = self.slew_l[x as usize];
                    x -= 1;
                }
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
            if self.was_pos_clip_l || self.was_neg_clip_l {
                {
                    let mut x: i32 = spacing;
                    while x > 0 {
                        self.last_sample_l += self.intermediate_l[x as usize];
                        x -= 1;
                    }
                }
                self.last_sample_l /= f64::from(spacing);
            }
            let mut final_slew: f64 = 0.0;
            {
                let mut x: i32 = i32::wrapping_mul(spacing, 2);
                while x >= 0 {
                    if final_slew < self.slew_l[x as usize] {
                        final_slew = self.slew_l[x as usize];
                    }
                    x -= 1;
                }
            }
            let mut postclip: f64 = 0.94 / (1.0 + final_slew * 1.3986013);
            if input_sample_l > postclip {
                input_sample_l = postclip;
            }
            if input_sample_l < -postclip {
                input_sample_l = -postclip;
            }
            noise = 1.0 - f64::from(self.noise.right) / crate::noise::UINT_MAX * 0.076;
            if self.was_pos_clip_r {
                if input_sample_r < self.last_sample_r {
                    self.last_sample_r = 0.9085097 * noise + input_sample_r * (1.0 - noise);
                } else {
                    self.last_sample_r = 0.94;
                }
            }
            self.was_pos_clip_r = false;
            if input_sample_r > 0.9085097 {
                self.was_pos_clip_r = true;
                input_sample_r = 0.9085097 * noise + self.last_sample_r * (1.0 - noise);
            }
            if self.was_neg_clip_r {
                if input_sample_r > self.last_sample_r {
                    self.last_sample_r = -0.9085097 * noise + input_sample_r * (1.0 - noise);
                } else {
                    self.last_sample_r = -0.94;
                }
            }
            self.was_neg_clip_r = false;
            if input_sample_r < -0.9085097 {
                self.was_neg_clip_r = true;
                input_sample_r = -0.9085097 * noise + self.last_sample_r * (1.0 - noise);
            }
            self.slew_r[i32::wrapping_mul(spacing, 2) as usize] =
                f64::abs(self.last_sample_r - input_sample_r);
            {
                let mut x: i32 = i32::wrapping_mul(spacing, 2);
                while x > 0 {
                    self.slew_r[(x - 1) as usize] = self.slew_r[x as usize];
                    x -= 1;
                }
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
            if self.was_pos_clip_r || self.was_neg_clip_r {
                {
                    let mut x: i32 = spacing;
                    while x > 0 {
                        self.last_sample_r += self.intermediate_r[x as usize];
                        x -= 1;
                    }
                }
                self.last_sample_r /= f64::from(spacing);
            }
            final_slew = 0.0;
            {
                let mut x: i32 = i32::wrapping_mul(spacing, 2);
                while x >= 0 {
                    if final_slew < self.slew_r[x as usize] {
                        final_slew = self.slew_r[x as usize];
                    }
                    x -= 1;
                }
            }
            postclip = 0.94 / (1.0 + final_slew * 1.3986013);
            if input_sample_r > postclip {
                input_sample_r = postclip;
            }
            if input_sample_r < -postclip {
                input_sample_r = -postclip;
            }
            crate::noise::xorshift(&mut self.noise.left);
            crate::noise::xorshift(&mut self.noise.right);
            *left_sample = input_sample_l;
            *right_sample = input_sample_r;
        }
    }
}
