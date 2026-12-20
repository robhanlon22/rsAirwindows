use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "kPlateD",
    &[
        Parameter::percent("Input Pad", 1.0),
        Parameter::new("Damping", 0.5).linear(0.0, 10.0),
        Parameter::new("Low Cut", 1.0).linear(0.0, 3.0),
        Parameter::new("Predelay", 0.0)
            .curve(|x| x.powi(2) * 0.5)
            .unit("s"),
        Parameter::percent("Wetness", 0.25),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
