use airwindows_dsp::{Metadata, Parameter, biquad};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Biquad2",
    "rsbiqe",
    &[
        Parameter::new("Type", 1.0).curve(biquad::filter_type),
        Parameter::new("Freq", 0.5).curve(|x| x * x * 0.9999 + 0.0001),
        Parameter::new("Q", 0.5).curve(|x| x * x * 49.99 + 0.01),
        Parameter::new("Output", 1.0),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
);
