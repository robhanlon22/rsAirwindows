//! Lowpass2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, adaptive_cut::Cascade};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Lowpass2",
    "rslowt",
    &[
        Parameter::new("Lowpass", 0.0),
        Parameter::new("Sft/Hrd", 0.5).linear(-1.0, 1.0),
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
        // Only the double-precision Lowpass2 path adds the tightness offset.
        let cutoff = if precision.is_single() {
            cutoff
        } else {
            cutoff + tight.abs()
        };
        self.0.process(
            precision,
            [cutoff, tight, poles, wet],
            left,
            right,
            |_, low| low,
        );
    }
}
