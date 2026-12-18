use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Pear",
    &[
        Parameter::percent("Frequency Step", 1.0),
        Parameter::new("Stages", 0.5)
            .curve(|x| f64::from((x as f32 * 10.0).ceil()))
            .unit("stages"),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
);
