//! PurestConsole3Buss · Airwindows (MIT)
use crate::console::curve::bit_shift_buss;
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("PurestConsole3Buss", "rspcof", &[]);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<0> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = input.map(bit_shift_buss);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
