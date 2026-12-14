//! Meltdown · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Meltdown", "rsmtdn", &[Parameter::new("Dry/Wet", 0.0)]);

#[derive(Debug)]
struct State {
    prev_buffer_gain_l: f64,
    prev_buffer_gain_r: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            prev_buffer_gain_l: 0.0,
            prev_buffer_gain_r: 1.0,
            noise: crate::noise::Stereo::default(),
        };
        state.prev_buffer_gain_l = state.prev_buffer_gain_r;
        state
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_dry_wet] = params;
        let mut sample_frames = left.len() as i32;
        let mut n_prescan_frames: i32 = sample_frames;
        let meltdown: f64 = 1.0 - f64::powf(1.0 - f64::from(control_dry_wet), 3.0);
        let mut highest_buffer_gain_l: f64 = 0.0;
        let mut highest_buffer_gain_r: f64 = 0.0;
        let mut highest_gain_pos_l: i32 = 0;
        let mut highest_gain_pos_r: i32 = 0;
        let prescan_window: i32 = (0.16180339887498948 * f64::from(sample_frames)) as i32;
        if self.prev_buffer_gain_l > 0.0 {
            self.prev_buffer_gain_l = 1.0 / self.prev_buffer_gain_l;
        }
        if self.prev_buffer_gain_r > 0.0 {
            self.prev_buffer_gain_r = 1.0 / self.prev_buffer_gain_r;
        }
        for (&prescan_l, &prescan_r) in left.iter().zip(right.iter()) {
            n_prescan_frames -= 1;
            if self.prev_buffer_gain_l < f64::abs(prescan_l) && n_prescan_frames < prescan_window {
                self.prev_buffer_gain_l = f64::abs(prescan_l);
            }
            if self.prev_buffer_gain_r < f64::abs(prescan_r) && n_prescan_frames < prescan_window {
                self.prev_buffer_gain_r = f64::abs(prescan_r);
            }
            if highest_buffer_gain_l < f64::abs(prescan_l) {
                highest_buffer_gain_l = f64::abs(prescan_l);
                highest_gain_pos_l = sample_frames - n_prescan_frames;
            }
            if highest_buffer_gain_r < f64::abs(prescan_r) {
                highest_buffer_gain_r = f64::abs(prescan_r);
                highest_gain_pos_r = sample_frames - n_prescan_frames;
            }
        }
        if highest_buffer_gain_l < 1.0 - meltdown {
            highest_buffer_gain_l = 1.0 - meltdown;
        }
        if highest_buffer_gain_r < 1.0 - meltdown {
            highest_buffer_gain_r = 1.0 - meltdown;
        }
        if highest_buffer_gain_l > 0.0 {
            highest_buffer_gain_l = 1.0 / highest_buffer_gain_l;
        }
        if highest_buffer_gain_r > 0.0 {
            highest_buffer_gain_r = 1.0 / highest_buffer_gain_r;
        }
        if self.prev_buffer_gain_l > 0.0 {
            self.prev_buffer_gain_l = 1.0 / self.prev_buffer_gain_l;
        }
        if self.prev_buffer_gain_r > 0.0 {
            self.prev_buffer_gain_r = 1.0 / self.prev_buffer_gain_r;
        }
        let in_frames_to_process: i32 = sample_frames;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut ramp_gain_l: f64 = highest_buffer_gain_l;
            let mut ramp_gain_r: f64 = highest_buffer_gain_r;
            if i32::wrapping_abs(in_frames_to_process - sample_frames) < highest_gain_pos_l {
                ramp_gain_l = self.prev_buffer_gain_l
                    + (highest_buffer_gain_l - self.prev_buffer_gain_l)
                        * f64::from((in_frames_to_process - sample_frames) / highest_gain_pos_l);
            }
            if i32::wrapping_abs(in_frames_to_process - sample_frames) < highest_gain_pos_r {
                ramp_gain_r = self.prev_buffer_gain_r
                    + (highest_buffer_gain_r - self.prev_buffer_gain_r)
                        * f64::from((in_frames_to_process - sample_frames) / highest_gain_pos_r);
            }
            input_sample_l = (input_sample_l * ramp_gain_l).clamp(-1.0, 1.0) * meltdown
                + input_sample_l * (1.0 - meltdown);
            input_sample_r = (input_sample_r * ramp_gain_r).clamp(-1.0, 1.0) * meltdown
                + input_sample_r * (1.0 - meltdown);
            [*left_sample, *right_sample] = self
                .noise
                .output_decorrelated([input_sample_l, input_sample_r], precision);
        }
        self.prev_buffer_gain_l = highest_buffer_gain_l;
        self.prev_buffer_gain_r = highest_buffer_gain_r;
    }
}
