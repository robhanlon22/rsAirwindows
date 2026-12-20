use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BitGlitter",
    &[
        Parameter::new("Input Gain", 0.5)
            .linear(-180.0 / 7.0, 180.0 / 7.0)
            .unit("dB"),
        Parameter::percent("Glitter", 0.0),
        Parameter::new("Output Gain", 0.5)
            .linear(-180.0 / 7.0, 180.0 / 7.0)
            .unit("dB"),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
