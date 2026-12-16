use airwindows_dsp::{Metadata, Parameter, biquad};

#[expect(
    clippy::approx_constant,
    reason = "Preserve Airwindows’ rounded Q default in saved sessions"
)]
pub(super) const METADATA: Metadata = Metadata::stereo(
    "BiquadNonLin",
    "rsbinl",
    &[
        Parameter::new("Type", 0.0),
        Parameter::new("Freq", 0.5).curve(biquad::frequency),
        Parameter::new("Q", 0.7071).curve(biquad::resonance),
        Parameter::new("NonLin", 0.0),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
);
