//! Pafnuty2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Pafnuty2",
    "rspaf2",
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
        Parameter::new("Inv/Wet", 0.5).linear(-1.0, 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let harmonics = crate::harmonics::Harmonics::<9>::new(params);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = input.map(|x| harmonics.process(x));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
