//! Pafnuty · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, harmonics, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Pafnuty",
    "rsnuty",
    &[
        Parameter::new("Second", 0.5).linear(-1.0, 1.0),
        Parameter::new("Third", 0.5).linear(-1.0, 1.0),
        Parameter::new("Fourth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Fifth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Sixth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Seventh", 0.5).linear(-1.0, 1.0),
        Parameter::new("Eighth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Ninth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tenth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Elevnth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Twelvth", 0.5).linear(-1.0, 1.0),
        Parameter::new("Thirtnh", 0.5).linear(-1.0, 1.0),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
}

impl Kernel<13> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 13],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let harmonics = harmonics::Harmonics::<12>::new(params);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = input.map(|x| harmonics.process(x));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
