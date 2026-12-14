//! Hermepass · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Hermepass",
    "rsherm",
    &[Parameter::new("Cutoff", 0.5), Parameter::new("Slope", 0.5)],
);

use crate::variable_highpass::{Highpass, Settings};

#[derive(Default)]
struct State {
    channels: [Highpass; 2],
    noise: crate::noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(rate, *params);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| self.channels[i].process(input[i], &settings));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
