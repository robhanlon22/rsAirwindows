//! BitShiftPan · Airwindows (MIT)
use crate::{bit_shift, Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BitShiftPan",
    "rsbitp",
    &[Parameter::new("Vol", 0.5), Parameter::new("Pan", 0.5)],
);

#[derive(Debug, Default)]
struct State;

impl Kernel<2> for State {
    fn render(
        &mut self,
        _precision: crate::Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[volume, pan] = params;
        let [gain_l, gain_r] = bit_shift::pan(bit_shift::volume_steps(volume), pan);
        for (left_sample, right_sample) in left.iter_mut().zip(right) {
            *left_sample *= gain_l;
            *right_sample *= gain_r;
        }
    }
}
