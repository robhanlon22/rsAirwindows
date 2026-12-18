use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Balanced",
    &[Parameter::new("Bit Shift", 0.0).curve(shift).unit("bits")],
);

pub(super) fn shift(value: f64) -> f64 {
    (value * 8.0).trunc()
}
