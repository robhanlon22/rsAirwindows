use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "FromTape",
    &[
        Parameter::new("Louder", 0.5).linear(0.0, 2.0),
        Parameter::percent("Softer", 0.5),
        Parameter::percent("Weight", 0.5),
        Parameter::new("Output", 0.5).gain_db(2.0, 1.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
