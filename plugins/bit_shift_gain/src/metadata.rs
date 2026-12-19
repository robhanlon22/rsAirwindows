use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BitShiftGain",
    &[Parameter::new("Bit Shift", 0.5)
        .curve(|x| f64::from((x as f32 * 32.0 - 16.0).trunc()))
        .unit("bits")],
)
.with_tail(|_| 0);
