use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Ultralight",
    &[
        Parameter::new("Damping", 0.65).curve(|x| (x * 9.99).trunc()),
        Parameter::new("Furnishing", 0.75).curve(|x| (x * 4.99).trunc()),
        Parameter::new("Solid Walls", 0.75).curve(|x| (x * 4.99).trunc()),
        Parameter::new("Reflective Walls", 0.75)
            .short("Reflectivity")
            .curve(|x| (x * 4.99).trunc()),
        Parameter::new("Predelay", 0.54)
            .curve(|x| (x * 64.0 * x * 64.0).trunc() / 48.0)
            .unit("ms"),
        Parameter::percent("Dry/Wet", 0.5),
        Parameter::percent("Distance", 0.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<48000>, 48);
