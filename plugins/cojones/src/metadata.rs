use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Cojones",
    &[
        Parameter::new("Breathy", 0.5).gain_db(2.0, 1.0),
        Parameter::new("Edge", 0.5).gain_db(2.0, 1.0),
        Parameter::new("Body", 0.5).gain_db(2.0, 1.0),
        Parameter::new("Output", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
