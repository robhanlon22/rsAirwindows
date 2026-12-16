//! BitShiftPan · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, bit_shift, routing};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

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
