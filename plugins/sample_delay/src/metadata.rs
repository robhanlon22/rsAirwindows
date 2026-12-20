use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SampleDelay",
    &[
        Parameter::new("Coarse Delay", 0.0)
            .linear(0.0, 100.0)
            .unit("ms"),
        Parameter::new("Fine Delay", 0.0)
            .linear(0.0, 10. / 44.1)
            .unit("ms"),
        Parameter::new("Fractional Delay", 0.0)
            .short("Fraction")
            .linear(0., 1. / 44.1)
            .unit("ms"),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
)
.with_tail(|rate| airwindows_dsp::delay::alignment_tail(rate, 10));
