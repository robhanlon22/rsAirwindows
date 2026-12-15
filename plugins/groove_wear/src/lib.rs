//! GrooveWear · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::vinyl;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "GrooveWear",
    "rsgrvw",
    &[
        Parameter::new("Wear", 0.064),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    wear: vinyl::Wear,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [wear, amount] = params.map(f64::from);
        let weights = vinyl::weights(wear.powf(2.0) * 19.0 + 1.0);
        let mix = math::stage_mix(amount).map(|wet| wet * 0.5);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = self.wear.process(input, &weights, mix);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
