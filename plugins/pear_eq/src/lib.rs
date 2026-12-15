//! PearEQ · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PearEQ",
    "rspeaq",
    &[
        Parameter::new("High", 0.5),
        Parameter::new("HMid", 0.5),
        Parameter::new("Mid", 0.5),
        Parameter::new("LMid", 0.5),
        Parameter::new("Bass", 0.5),
        Parameter::new("Sub", 0.5),
    ],
);

use airwindows_dsp::pear::{Pole, equalize, frequencies};

#[derive(Default)]
struct State {
    channels: [[[Pole; 5]; 9]; 2],
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let frequencies = frequencies(rate, [0.85, 1.9, 4.1, 6.2, 7.7]);
        let level = |v: f32| (f64::from(v) + 0.5).sqrt();
        let gains = std::array::from_fn(|i| level(params[i]));
        let bass = level(params[5]);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let frame = std::array::from_fn(|i| {
                equalize(input[i], &mut self.channels[i], frequencies, gains, bass)
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
