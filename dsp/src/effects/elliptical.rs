//! Elliptical · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Elliptical",
    "rselli",
    &[Parameter::new("Cutoff", 0.5), Parameter::new("Slope", 0.5)],
);

use crate::variable_highpass::{Highpass, Settings};

#[derive(Default)]
struct State {
    side: Highpass,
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
            let [mid, side] = crate::routing::sum_difference(input);
            let frame = crate::routing::decode(mid, self.side.process(side, &settings));
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
