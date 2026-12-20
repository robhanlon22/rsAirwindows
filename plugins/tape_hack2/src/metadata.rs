use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "TapeHack2",
    &[
        Parameter::new("Input", 0.1).gain_db(10.0, 1.0),
        Parameter::new("Output", 1.0).gain_db(0.9239, 1.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 48);
