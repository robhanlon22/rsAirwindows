//! C5RawChannel · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("C5RawChannel", "rsconn", &[Parameter::new("Center", 0.0)]);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    last_fx_channel_l: f64,
    last_sample_channel_l: f64,
    last_fx_channel_r: f64,
    last_sample_channel_r: f64,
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
        let &[control_center] = params;
        let mut centering = f64::from(control_center) * 0.5;
        centering = 1.0 - f64::powf(centering, 5.0);
        let mut difference_l: f64;
        let mut difference_r: f64;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            difference_l = self.last_sample_channel_l - input_sample_l;
            self.last_sample_channel_l = input_sample_l;
            difference_r = self.last_sample_channel_r - input_sample_r;
            self.last_sample_channel_r = input_sample_r;
            difference_l = difference_l.clamp(-1.0, 1.0);
            difference_r = difference_r.clamp(-1.0, 1.0);
            input_sample_l = self.last_fx_channel_l + f64::asin(difference_l);
            self.last_fx_channel_l = input_sample_l;
            if centering < 1.0 {
                self.last_fx_channel_l *= centering;
            }
            input_sample_r = self.last_fx_channel_r + f64::asin(difference_r);
            self.last_fx_channel_r = input_sample_r;
            if centering < 1.0 {
                self.last_fx_channel_r *= centering;
            }
            self.last_fx_channel_l = self.last_fx_channel_l.clamp(-1.0, 1.0);
            self.last_fx_channel_r = self.last_fx_channel_r.clamp(-1.0, 1.0);
            input_sample_l = input_sample_l.clamp(-1.57079633, 1.57079633);
            input_sample_l = f64::sin(input_sample_l);
            input_sample_r = input_sample_r.clamp(-1.57079633, 1.57079633);
            input_sample_r = f64::sin(input_sample_r);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
