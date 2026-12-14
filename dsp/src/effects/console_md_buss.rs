//! ConsoleMDBuss · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("ConsoleMDBuss", "rscmcd", &[Parameter::new("Master", 1.0)]);

#[derive(Debug)]
struct State {
    last_sinew_l: f64,
    last_sinew_r: f64,
    gain_a: f64,
    gain_b: f64,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        let mut state = Self {
            last_sinew_l: 0.0,
            last_sinew_r: 0.0,
            gain_a: 0.0,
            gain_b: 0.0,
            noise: crate::noise::Stereo::default(),
        };
        state.last_sinew_l = state.last_sinew_r;
        state.gain_b = 1.0;
        state.gain_a = state.gain_b;
        state
    }
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_master] = params;
        let mut sample_frames = left.len() as i32;
        let in_frames_to_process: i32 = sample_frames;
        let overallscale = crate::math::scale(sample_rate);
        self.gain_a = self.gain_b;
        self.gain_b = f64::from(control_master.sqrt());
        let thresh_sinew: f64 = 0.5171104 / overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            sample_frames -= 1;
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut temp: f64 = f64::from(sample_frames) / f64::from(in_frames_to_process);
            let gain: f64 = self.gain_a * temp + self.gain_b * (1.0 - temp);
            if gain < 1.0 {
                input_sample_l *= gain;
                input_sample_r *= gain;
            }
            input_sample_l = input_sample_l.clamp(-1.0, 1.0);
            input_sample_l = f64::asin(input_sample_l * f64::abs(input_sample_l))
                / (if f64::abs(input_sample_l) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_l)
                })
                * 0.6180339887498949
                + f64::asin(input_sample_l) * 0.381966011250105;
            input_sample_r = input_sample_r.clamp(-1.0, 1.0);
            input_sample_r = f64::asin(input_sample_r * f64::abs(input_sample_r))
                / (if f64::abs(input_sample_r) == 0.0 {
                    1.0
                } else {
                    f64::abs(input_sample_r)
                })
                * 0.6180339887498949
                + f64::asin(input_sample_r) * 0.381966011250105;
            if gain < 1.0 {
                input_sample_l *= gain;
                input_sample_r *= gain;
            }
            temp = input_sample_l;
            let mut clamp: f64 = input_sample_l - self.last_sinew_l;
            self.last_sinew_l = self.last_sinew_l.clamp(-1.0, 1.0);
            let mut sinew: f64 = thresh_sinew * f64::cos(self.last_sinew_l);
            if clamp > sinew {
                temp = self.last_sinew_l + sinew;
            }
            if -clamp > sinew {
                temp = self.last_sinew_l - sinew;
            }
            self.last_sinew_l = temp;
            input_sample_l = self.last_sinew_l;
            temp = input_sample_r;
            clamp = input_sample_r - self.last_sinew_r;
            self.last_sinew_r = self.last_sinew_r.clamp(-1.0, 1.0);
            sinew = thresh_sinew * f64::cos(self.last_sinew_r);
            if clamp > sinew {
                temp = self.last_sinew_r + sinew;
            }
            if -clamp > sinew {
                temp = self.last_sinew_r - sinew;
            }
            self.last_sinew_r = temp;
            input_sample_r = self.last_sinew_r;
            if gain < 1.0 {
                input_sample_l *= gain;
                input_sample_r *= gain;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
