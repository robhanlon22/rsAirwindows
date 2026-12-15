//! MidBump · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::mid_bump::{self, Equalizer};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "MidBump",
    "rsmidb",
    &[
        Parameter::new("High", 0.0),
        Parameter::new("HighF", 0.5),
        Parameter::new("HighQ", 0.5),
        Parameter::new("Mid", 0.0),
        Parameter::new("MidF", 0.5),
        Parameter::new("MidQ", 0.5),
        Parameter::new("Low", 0.0),
        Parameter::new("LowF", 0.5),
        Parameter::new("LowQ", 0.5),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    channels: [Equalizer; 2],
}

impl Kernel<9> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 9],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = (1.0 / 48000.0) * rate;
        let (tuning, oversample) = mid_bump::tune(scale, params.map(f64::from));
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output =
                std::array::from_fn(|i| self.channels[i].process(input[i], &tuning, oversample));
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
