use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "MatrixVerb",
    &[
        Parameter::percent("Filter", 1.0),
        Parameter::percent("Damping", 0.0),
        Parameter::percent("Speed", 0.0),
        Parameter::percent("Vibrato", 0.0),
        Parameter::percent("Room Size", 0.5),
        Parameter::percent("Flavor", 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
