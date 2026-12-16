use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PurestEcho",
    "rspech",
    &[
        Parameter::new("Time", 1.0),
        Parameter::new("Tap 1", 1.0),
        Parameter::new("Tap 2", 0.0),
        Parameter::new("Tap 3", 0.0),
        Parameter::new("Tap 4", 0.0),
    ],
);
