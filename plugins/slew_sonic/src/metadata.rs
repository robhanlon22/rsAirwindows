use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SlewSonic",
    &[
        Parameter::new("Mute", 0.5).linear(5.0, 25.0).unit("kHz"),
        Parameter::percent("Brightness", 0.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 47);
