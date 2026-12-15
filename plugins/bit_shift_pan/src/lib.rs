//! BitShiftPan · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, bit_shift, routing};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "BitShiftPan",
    "rsbitp",
    &[Parameter::new("Vol", 0.5), Parameter::new("Pan", 0.5)],
);

#[derive(Debug, Default)]
struct State;

impl Kernel<2> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[volume, pan] = params;
        let [gain_l, gain_r] = bit_shift::pan(bit_shift::volume_steps(volume), pan);
        routing::apply_gains(left, right, [gain_l, gain_r]);
    }
}
