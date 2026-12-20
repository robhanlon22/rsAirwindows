use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Donut",
    &[
        Parameter::percent("Attack", 0.5),
        Parameter::percent("Release", 0.5),
        Parameter::percent("Base Frequency", 1.0),
        Parameter::percent("Frequency Sweep", 0.5).short("Freq Sweep"),
        Parameter::percent("Base Resonance", 0.0),
        Parameter::percent("Resonance Sweep", 0.5).short("Res Sweep"),
        Parameter::percent("Output", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
