use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Baxandall2",
    &[
        Parameter::new("Treble", 0.5).linear(-24.0, 24.0).unit("dB"),
        Parameter::new("Bass", 0.5).linear(-24.0, 24.0).unit("dB"),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
