use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Highpass2",
    &[
        Parameter::percent("Highpass", 0.0),
        Parameter::new("Loose/Tight", 0.5).linear(-1.0, 1.0),
        Parameter::new("Poles", 0.25).linear(0.0, 4.0).unit("poles"),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
