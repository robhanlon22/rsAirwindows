use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeRez4",
    "rsdrz4",
    &[
        Parameter::new("DownRez", 0.618),
        Parameter::new("Bright", 0.618),
        Parameter::new("Bassis", 0.382),
        Parameter::new("Output", 1.0),
    ],
);
