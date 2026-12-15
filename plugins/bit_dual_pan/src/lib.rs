//! BitDualPan · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, bit_shift};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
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

fn pan_gains(volume: f32, pan: f32) -> [f64; 2] {
    bit_shift::pan(bit_shift::volume_steps(volume), pan)
}
impl Kernel<4> for State {
    fn render(
        &mut self,
        _precision: Precision,
        _sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[left_volume, left_pan, right_volume, right_pan] = params;
        let a = pan_gains(left_volume, left_pan);
        let b = pan_gains(right_volume, right_pan);
        for (l, r) in left.iter_mut().zip(right) {
            [*l, *r] = [*l * a[0] + *r * b[0], *l * a[1] + *r * b[1]];
        }
    }
}
