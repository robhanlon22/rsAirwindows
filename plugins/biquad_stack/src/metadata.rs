use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BiquadStack",
    &[
        Parameter::new("Frequency", 0.5)
            .curve(|x| x.powf(4.0) * 19_980.0 + 20.0)
            .unit("Hz"),
        Parameter::percent("Level", 0.5),
        Parameter::percent("Resonance", 0.5),
    ],
);
