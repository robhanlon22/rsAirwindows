use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ConsoleMDChannel",
    &[
        Parameter::percent("Treble", 0.5),
        Parameter::percent("Mid Frequency", 0.25),
        Parameter::percent("Mid Peak", 0.0),
        Parameter::percent("Bass", 0.5),
        Parameter::new("Pan", 0.5).bipolar_percent(),
        Parameter::percent("Fader", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::minimum_latency::<96000>, 48);
