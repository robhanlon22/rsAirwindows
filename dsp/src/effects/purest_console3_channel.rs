//! PurestConsole3Channel · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("PurestConsole3Channel", "rspcog", &[]);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            input_sample_l += f64::powf(input_sample_l, 5.0) / 128.0
                + f64::powf(input_sample_l, 9.0) / 262144.0
                - (f64::powf(input_sample_l, 3.0) / 8.0 + f64::powf(input_sample_l, 7.0) / 4096.0);
            input_sample_r += f64::powf(input_sample_r, 5.0) / 128.0
                + f64::powf(input_sample_r, 9.0) / 262144.0
                - (f64::powf(input_sample_r, 3.0) / 8.0 + f64::powf(input_sample_r, 7.0) / 4096.0);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
