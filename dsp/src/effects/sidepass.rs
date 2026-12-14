//! Sidepass · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Sidepass", "rssidp", &[Parameter::new("Cutoff", 0.0)]);

#[derive(Debug)]
struct State {
    iir_sample_a: f64,
    iir_sample_b: f64,
    flip: bool,
    noise: crate::noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            iir_sample_a: 0.0,
            iir_sample_b: 0.0,
            flip: true,
            noise: crate::noise::Stereo::default(),
        }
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
        let &[control_cutoff] = params;
        let overallscale = crate::math::scale(sample_rate);
        let iir_amount = f64::powf(f64::from(control_cutoff), 3.0) / overallscale;
        let mut input_sample_l: f64;
        let mut input_sample_r: f64;
        let mut mid: f64;
        let mut side: f64;
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            [input_sample_l, input_sample_r] = self.noise.input(*left_sample, *right_sample);
            mid = input_sample_l + input_sample_r;
            side = input_sample_l - input_sample_r;
            if self.flip {
                self.iir_sample_a = self.iir_sample_a * (1.0 - iir_amount) + side * iir_amount;
                side -= self.iir_sample_a;
            } else {
                self.iir_sample_b = self.iir_sample_b * (1.0 - iir_amount) + side * iir_amount;
                side -= self.iir_sample_b;
            }
            input_sample_l = (mid + side) / 2.0;
            input_sample_r = (mid - side) / 2.0;
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
