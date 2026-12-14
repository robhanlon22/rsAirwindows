//! Sinew · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Sinew", "rssinw", &[Parameter::new("Sinew", 0.5)]);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
    last_sinew_l: f64,
    last_sinew_r: f64,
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
        let &[control_sinew] = params;
        let overallscale = crate::math::scale(sample_rate);
        let thresh_sinew = f64::powf(1.0 - f64::from(control_sinew), 4.0) / overallscale;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            let mut temp: f64 = input_sample_l;
            let mut clamp: f64 = input_sample_l - self.last_sinew_l;
            let mut sinew: f64 = thresh_sinew * f64::cos(self.last_sinew_l * self.last_sinew_l);
            if clamp > sinew {
                temp = self.last_sinew_l + sinew;
            }
            if -clamp > sinew {
                temp = self.last_sinew_l - sinew;
            }
            self.last_sinew_l = temp;
            input_sample_l = self.last_sinew_l;
            self.last_sinew_l = self.last_sinew_l.clamp(-1.0, 1.0);
            temp = input_sample_r;
            clamp = input_sample_r - self.last_sinew_r;
            sinew = thresh_sinew * f64::cos(self.last_sinew_r * self.last_sinew_r);
            if clamp > sinew {
                temp = self.last_sinew_r + sinew;
            }
            if -clamp > sinew {
                temp = self.last_sinew_r - sinew;
            }
            self.last_sinew_r = temp;
            input_sample_r = self.last_sinew_r;
            self.last_sinew_r = self.last_sinew_r.clamp(-1.0, 1.0);
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
