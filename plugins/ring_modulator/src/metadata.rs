use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "RingModulator",
    "rsrmod",
    &[
        Parameter::new("Freq", 0.5),
        Parameter::new("Freq", 0.5),
        Parameter::new("Soar", 0.0),
        Parameter::new("Dry/Wet", 0.0),
    ],
);
