//! PearLiteEQ · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PearLiteEQ",
    "rspeap",
    &[
        Parameter::new("High", 0.5),
        Parameter::new("HMid", 0.5),
        Parameter::new("LMid", 0.5),
        Parameter::new("Bass", 0.5),
    ],
);

use crate::pear::{Pole, equalize, frequencies};

#[derive(Default)]
struct State {
    channels: [[[Pole; 3]; 8]; 2],
    noise: crate::noise::Stereo,
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let frequencies = frequencies(rate, [0.85, 4.1, 7.1]);
        let level = |v: f32| (f64::from(v) + 0.5).sqrt();
        let gains = std::array::from_fn(|i| level(params[i]));
        let bass = level(params[3]);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                equalize(input[i], &mut self.channels[i], frequencies, gains, bass)
            });
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}
