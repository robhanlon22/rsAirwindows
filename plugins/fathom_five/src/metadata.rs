use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "FathomFive",
    &[
        Parameter::percent("Root Note", 1.0),
        Parameter::percent("Sub Octave", 0.0),
        Parameter::percent("Frequency", 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
