use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Baxandall",
    &[
        Parameter::new("Treble", 0.5).linear(-15.0, 15.0).unit("dB"),
        Parameter::new("Bass", 0.5).linear(-15.0, 15.0).unit("dB"),
        Parameter::new("Output", 0.5).linear(-15.0, 15.0).unit("dB"),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
