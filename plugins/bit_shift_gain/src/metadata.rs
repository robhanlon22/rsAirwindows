use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BitShiftGain",
    "rsbtsh",
    &[Parameter::new("BitShift", 0.5)
        .curve(|x| (x * 32.0 - 16.0).trunc())
        .unit("bits")],
);
