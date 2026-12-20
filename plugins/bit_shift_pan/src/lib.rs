//! BitShiftPan · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, bit_shift, ramp};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State(ramp::Gains<2>);

impl Kernel<2> for State {
    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[volume, pan] = params;
        let gains = bit_shift::pan(bit_shift::volume_steps(volume), pan);
        let mut levels = self.0.block(gains, rate);
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = levels();
            *l *= a;
            *r *= b;
        }
    }
}
