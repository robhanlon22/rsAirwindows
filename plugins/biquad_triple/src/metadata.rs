use airwindows_dsp::{Metadata, Parameter, biquad};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BiquadTriple",
    "rsbqtr",
    &[
        Parameter::new("Type", 1.0).curve(biquad::filter_type),
        Parameter::new("Freq", 0.5).curve(biquad::frequency),
        Parameter::new("Q", 0.5).curve(biquad::resonance),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
);
