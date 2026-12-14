//! TapeHack · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TapeHack",
    "rsthak",
    &[
        Parameter::new("Input", 0.1),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        _rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [gain, trim, wet] = params.map(f64::from);
        let drive = gain * 10.0;
        let pad = trim * 0.9239;
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output =
                input.map(|x| crate::clip::soft_saturate(x * drive) * pad * wet + x * (1.0 - wet));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
