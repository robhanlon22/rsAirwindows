use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Exciter",
    "rsexci",
    &[Parameter::new("Freq", 0.6), Parameter::new("Excite", 0.0)],
);
