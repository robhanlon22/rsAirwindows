use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Verbity2",
    "rsvbt2",
    &[
        Parameter::new("RmSize", 0.5),
        Parameter::new("Sustain", 0.5),
        Parameter::new("Mulch", 0.5),
        Parameter::new("Wetness", 1.0),
    ],
);
