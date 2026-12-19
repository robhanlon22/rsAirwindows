use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SampleDelay",
    &[
        Parameter::new("Coarse Delay", 0.0)
            .linear(0.0, 100.0)
            .unit("ms"),
        Parameter::new("Fine Delay", 0.0)
            .linear(0.0, 10.0)
            .unit("samples"),
        Parameter::new("Fractional Delay", 0.0)
            .short("Fraction")
            .unit("samples"),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
)
.with_tail(|rate| (rate / 10.).ceil() as u32 + 11);
