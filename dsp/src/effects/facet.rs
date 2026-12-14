//! Facet · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("Facet", "rsfcet", &[Parameter::new("Facet", 1.0)]);

#[derive(Debug, Default)]
struct State {
    noise: crate::noise::Stereo,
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
        let &[control_facet] = params;
        let pos = f64::from(control_facet);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let [mut input_sample_l, mut input_sample_r] =
                self.noise.input(*left_sample, *right_sample);
            if input_sample_l > pos {
                input_sample_l = (input_sample_l - pos) * pos + pos;
            }
            if input_sample_l < -pos {
                input_sample_l = (input_sample_l + pos) * pos - pos;
            }
            if input_sample_r > pos {
                input_sample_r = (input_sample_r - pos) * pos + pos;
            }
            if input_sample_r < -pos {
                input_sample_r = (input_sample_r + pos) * pos - pos;
            }
            [*left_sample, *right_sample] = self
                .noise
                .output([input_sample_l, input_sample_r], precision);
        }
    }
}
