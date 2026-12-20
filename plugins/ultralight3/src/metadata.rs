use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Ultralight3",
    &[
        Parameter::new("Damping", 0.3).curve(|x| (x * 9.99).trunc()),
        Parameter::new("Bass Damping", 0.0).curve(|x| (x * 4.99).trunc()),
        Parameter::new("Treble Damping", 0.0).curve(|x| (x * 4.99).trunc()),
        Parameter::new("Predelay Index", 0.0).curve(|x| (x * 998.0).trunc()),
        Parameter::percent("Dry/Wet", 0.5),
        Parameter::percent("Front/Back", 0.0),
        Parameter::percent("Floor/Ceiling", 0.0),
        Parameter::percent("Distance", 0.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<48000>, 48);
