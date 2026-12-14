//! Console6Channel · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Console6Channel", "rscono", &[Parameter::new("Input", 1.0)]);

#[derive(Debug)]
struct State {
    in_trim_a: f64,
    in_trim_b: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            in_trim_a: 1.0,
            in_trim_b: 1.0,
            noise: crate::noise::Stereo::default(),
        }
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
        let &[control_input] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        self.in_trim_a = self.in_trim_b;
        self.in_trim_b = f64::from(control_input);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let in_trim: f64 = self.in_trim_a * temp + self.in_trim_b * (1.0 - temp);
            if in_trim != 1.0 {
                input_sample_l *= in_trim;
                input_sample_r *= in_trim;
            }
            if input_sample_l > 1.0 {
                input_sample_l = 1.0;
            } else if input_sample_l > 0.0 {
                input_sample_l = input_sample_l * (2.0 - input_sample_l);
            }
            if input_sample_l < -1.0 {
                input_sample_l = -1.0;
            } else if input_sample_l < 0.0 {
                input_sample_l = input_sample_l * (input_sample_l + 2.0);
            }
            if input_sample_r > 1.0 {
                input_sample_r = 1.0;
            } else if input_sample_r > 0.0 {
                input_sample_r = input_sample_r * (2.0 - input_sample_r);
            }
            if input_sample_r < -1.0 {
                input_sample_r = -1.0;
            } else if input_sample_r < 0.0 {
                input_sample_r = input_sample_r * (input_sample_r + 2.0);
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
