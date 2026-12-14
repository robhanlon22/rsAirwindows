//! Slew · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Slew", "rsslew", &[Parameter::new("Clamping", 0.0)]);

#[derive(Debug, Default)]
struct State {
    last_sample_l: f64,
    last_sample_r: f64,
    noise: crate::noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_clamping] = params;
        let overallscale = crate::math::scale(sample_rate);
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut output_sample_l: f64;
        let mut output_sample_r: f64;
        let mut clamp: f64;
        let threshold = f64::powf(f64::from(1.0f32 - control_clamping), 4.0) / overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            clamp = input_sample_l - self.last_sample_l;
            output_sample_l = input_sample_l;
            if clamp > threshold {
                output_sample_l = self.last_sample_l + threshold;
            }
            if -clamp > threshold {
                output_sample_l = self.last_sample_l - threshold;
            }
            self.last_sample_l = output_sample_l;
            clamp = input_sample_r - self.last_sample_r;
            output_sample_r = input_sample_r;
            if clamp > threshold {
                output_sample_r = self.last_sample_r + threshold;
            }
            if -clamp > threshold {
                output_sample_r = self.last_sample_r - threshold;
            }
            self.last_sample_r = output_sample_r;
            *left_sample = output_sample_l;
            *right_sample = output_sample_r;
        }
    }
}
