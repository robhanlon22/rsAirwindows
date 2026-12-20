use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "CloudCoat",
    &[
        Parameter::new("Pattern", 0.5).menu(airwindows_dsp::reverb::four::PATTERNS),
        Parameter::percent("Sustain", 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
