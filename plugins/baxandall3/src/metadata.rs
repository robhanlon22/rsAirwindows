use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Baxandall3",
    &[
        Parameter::percent("Input", 0.5),
        Parameter::percent("Treble", 0.5),
        Parameter::percent("Bass", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
