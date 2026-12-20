use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "TripleSpread",
    &[
        Parameter::new("Spread", 0.5).linear(-1.0, 1.0),
        Parameter::percent("Tightness", 0.5),
        Parameter::percent("Dry/Wet", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
