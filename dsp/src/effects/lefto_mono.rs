//! LeftoMono · Airwindows (MIT)
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("LeftoMono", "rslfto", &[]);

#[derive(Debug, Default)]
struct State;

impl Kernel<0> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _sample_rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            *right_sample = *left_sample;
        }
    }
}
