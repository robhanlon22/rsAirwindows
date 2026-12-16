//! GrooveWear · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, vinyl::Wear};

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
struct State(Wear);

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
        let mix = math::stage_mix(amount).map(|wet| wet * 0.5);
        self.0.process(precision, wear, mix, left, right);
    }
}
