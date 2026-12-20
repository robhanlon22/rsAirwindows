use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Disintegrate",
    &[
        Parameter::new("Operating Level", 0.5)
            .short("Level")
            .linear(60.0, 140.0)
            .unit("dB"),
        Parameter::percent("Buffer Size", 0.5),
        Parameter::percent("Layers", 0.2),
        Parameter::percent("Filter", 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
