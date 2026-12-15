//! Highpass2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, adaptive_cut::Cascade};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Highpass2",
    "rshpat",
    &[
        Parameter::new("Hipass", 0.0),
        Parameter::new("Ls/Tite", 0.5).linear(-1.0, 1.0),
        Parameter::new("Poles", 0.25).linear(0.0, 4.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State(Cascade);

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [cutoff, tight, poles, wet] = params.map(f64::from);
        let tight = tight * 2.0 - 1.0;

        self.0.process(
            precision,
            [cutoff, tight, poles, wet],
            left,
            right,
            |x, low| x - low,
        );
    }
}
