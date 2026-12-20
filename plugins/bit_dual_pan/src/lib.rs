//! BitDualPan · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, bit_shift};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State(airwindows_dsp::ramp::Gains<4>);

fn pan_gains(volume: f32, pan: f32) -> [f64; 2] {
    bit_shift::pan(bit_shift::volume_steps(volume), pan)
}
impl Kernel<4> for State {
    fn render(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[left_volume, left_pan, right_volume, right_pan] = params;
        let a = pan_gains(left_volume, left_pan);
        let b = pan_gains(right_volume, right_pan);
        let mut levels = self.0.block([a[0], a[1], b[0], b[1]], rate);
        for (l, r) in left.iter_mut().zip(right) {
            let [ll, lr, rl, rr] = levels();
            [*l, *r] = [*l * ll + *r * rl, *l * lr + *r * rr];
        }
    }
}
