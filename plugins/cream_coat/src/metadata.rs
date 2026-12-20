use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "CreamCoat",
    &[
        Parameter::new("Pattern", 0.5).menu(airwindows_dsp::reverb::four::PATTERNS),
        Parameter::percent("Feedback", 0.5),
        Parameter::percent("Rate Reduction", 1.0),
        Parameter::percent("Predelay", 0.0),
        Parameter::percent("Wetness", 0.25),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
