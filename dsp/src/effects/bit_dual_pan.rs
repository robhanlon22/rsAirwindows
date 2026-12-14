//! BitDualPan · Airwindows (MIT)
use crate::{bit_shift, Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BitDualPan",
    "rsbitd",
    &[
        Parameter::new("L Vol", 0.5),
        Parameter::new("L Pan", 0.0),
        Parameter::new("R Vol", 0.5),
        Parameter::new("R Pan", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State;

impl Kernel<4> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[left_volume, left_pan, right_volume, right_pan] = params;
        let [lgain_l, lgain_r] = bit_shift::pan(bit_shift::volume_steps(left_volume), left_pan);
        let [rgain_l, rgain_r] = bit_shift::pan(bit_shift::volume_steps(right_volume), right_pan);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            let mono_l: f64 = *left_sample;
            let mono_r: f64 = *right_sample;
            *left_sample = mono_l * lgain_l + mono_r * rgain_l;
            *right_sample = mono_l * lgain_r + mono_r * rgain_r;
        }
    }
}
