//! ClipOnly · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("ClipOnly", "rscloy", &[]).with_latency(1);

#[derive(Debug, Default)]
struct State {
    last_sample_l: f64,
    was_pos_clip_l: bool,
    was_neg_clip_l: bool,
    last_sample_r: f64,
    was_pos_clip_r: bool,
    was_neg_clip_r: bool,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        if precision.is_single() {
            return self.render_single(_sample_rate, params, left, right);
        }
        let hardness: f64 = 0.7390851332151606;
        let softness: f64 = 1.0 - hardness;
        let refclip: f64 = 0.9549925859;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            input_sample_l = *left_sample;
            input_sample_r = *right_sample;
            input_sample_l = input_sample_l.clamp(-4.0, 4.0);
            input_sample_r = input_sample_r.clamp(-4.0, 4.0);
            if self.was_pos_clip_l {
                if input_sample_l < self.last_sample_l {
                    self.last_sample_l = refclip * hardness + input_sample_l * softness;
                } else {
                    self.last_sample_l = self.last_sample_l * hardness + refclip * softness;
                }
            }
            self.was_pos_clip_l = false;
            if input_sample_l > refclip {
                self.was_pos_clip_l = true;
                input_sample_l = refclip * hardness + self.last_sample_l * softness;
            }
            if self.was_neg_clip_l {
                if input_sample_l > self.last_sample_l {
                    self.last_sample_l = -refclip * hardness + input_sample_l * softness;
                } else {
                    self.last_sample_l = self.last_sample_l * hardness + -refclip * softness;
                }
            }
            self.was_neg_clip_l = false;
            if input_sample_l < -refclip {
                self.was_neg_clip_l = true;
                input_sample_l = -refclip * hardness + self.last_sample_l * softness;
            }
            if self.was_pos_clip_r {
                if input_sample_r < self.last_sample_r {
                    self.last_sample_r = refclip * hardness + input_sample_r * softness;
                } else {
                    self.last_sample_r = self.last_sample_r * hardness + refclip * softness;
                }
            }
            self.was_pos_clip_r = false;
            if input_sample_r > refclip {
                self.was_pos_clip_r = true;
                input_sample_r = refclip * hardness + self.last_sample_r * softness;
            }
            if self.was_neg_clip_r {
                if input_sample_r > self.last_sample_r {
                    self.last_sample_r = -refclip * hardness + input_sample_r * softness;
                } else {
                    self.last_sample_r = self.last_sample_r * hardness + -refclip * softness;
                }
            }
            self.was_neg_clip_r = false;
            if input_sample_r < -refclip {
                self.was_neg_clip_r = true;
                input_sample_r = -refclip * hardness + self.last_sample_r * softness;
            }
            *left_sample = self.last_sample_l;
            *right_sample = self.last_sample_r;
            self.last_sample_l = input_sample_l;
            self.last_sample_r = input_sample_r;
        }
    }
}
// This processor has distinct arithmetic in the original float path.
impl State {
    fn render_single(
        &mut self,
        _sample_rate: f64,
        _params: &[f32],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let hardness: f64 = 0.7390851332151606;
        let softness: f64 = 1.0 - hardness;
        let refclip: f64 = 0.9549925859;
        let mut input_sample_l: f32;
        let mut input_sample_r: f32;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            input_sample_l = *left_sample as f32;
            input_sample_r = *right_sample as f32;
            if f64::from(input_sample_l) > 4.0 {
                input_sample_l = 4.0f32;
            }
            if f64::from(input_sample_l) < -4.0 {
                input_sample_l = -4.0f32;
            }
            if f64::from(input_sample_r) > 4.0 {
                input_sample_r = 4.0f32;
            }
            if f64::from(input_sample_r) < -4.0 {
                input_sample_r = -4.0f32;
            }
            if self.was_pos_clip_l {
                if f64::from(input_sample_l) < self.last_sample_l {
                    self.last_sample_l = refclip * hardness + f64::from(input_sample_l) * softness;
                } else {
                    self.last_sample_l = self.last_sample_l * hardness + refclip * softness;
                }
            }
            self.was_pos_clip_l = false;
            if f64::from(input_sample_l) > refclip {
                self.was_pos_clip_l = true;
                input_sample_l = (refclip * hardness + self.last_sample_l * softness) as f32;
            }
            if self.was_neg_clip_l {
                if f64::from(input_sample_l) > self.last_sample_l {
                    self.last_sample_l = -refclip * hardness + f64::from(input_sample_l) * softness;
                } else {
                    self.last_sample_l = self.last_sample_l * hardness + -refclip * softness;
                }
            }
            self.was_neg_clip_l = false;
            if f64::from(input_sample_l) < -refclip {
                self.was_neg_clip_l = true;
                input_sample_l = (-refclip * hardness + self.last_sample_l * softness) as f32;
            }
            if self.was_pos_clip_r {
                if f64::from(input_sample_r) < self.last_sample_r {
                    self.last_sample_r = refclip * hardness + f64::from(input_sample_r) * softness;
                } else {
                    self.last_sample_r = self.last_sample_r * hardness + refclip * softness;
                }
            }
            self.was_pos_clip_r = false;
            if f64::from(input_sample_r) > refclip {
                self.was_pos_clip_r = true;
                input_sample_r = (refclip * hardness + self.last_sample_r * softness) as f32;
            }
            if self.was_neg_clip_r {
                if f64::from(input_sample_r) > self.last_sample_r {
                    self.last_sample_r = -refclip * hardness + f64::from(input_sample_r) * softness;
                } else {
                    self.last_sample_r = self.last_sample_r * hardness + -refclip * softness;
                }
            }
            self.was_neg_clip_r = false;
            if f64::from(input_sample_r) < -refclip {
                self.was_neg_clip_r = true;
                input_sample_r = (-refclip * hardness + self.last_sample_r * softness) as f32;
            }
            *left_sample = self.last_sample_l;
            *right_sample = self.last_sample_r;
            self.last_sample_l = f64::from(input_sample_l);
            self.last_sample_r = f64::from(input_sample_r);
        }
    }
}
