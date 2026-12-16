use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "GrindAmp",
    "rsgrda",
    &[
        Parameter::new("Gain", 0.5),
        Parameter::new("Tone", 0.5),
        Parameter::new("Output", 0.8),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
