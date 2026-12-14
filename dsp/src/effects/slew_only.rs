//! SlewOnly · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>("SlewOnly", "rsslon", &[]);

#[derive(Debug, Default)]
struct State {
    last_sample_l: f64,
    last_sample_r: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut output_sample_l: f64;
        let mut output_sample_r: f64;
        let trim: f64 = 2.302585092994046;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            output_sample_l = (input_sample_l - self.last_sample_l) * trim;
            output_sample_r = (input_sample_r - self.last_sample_r) * trim;
            self.last_sample_l = input_sample_l;
            self.last_sample_r = input_sample_r;
            if output_sample_l > 1.0 {
                output_sample_l = 1.0;
            }
            if output_sample_r > 1.0 {
                output_sample_r = 1.0;
            }
            if output_sample_l < -1.0 {
                output_sample_l = -1.0;
            }
            if output_sample_r < -1.0 {
                output_sample_r = -1.0;
            }
            *left_sample = output_sample_l;
            *right_sample = output_sample_r;
        }
    }
}
