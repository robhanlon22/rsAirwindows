use airwindows_dsp::{Metadata, Parameter};

pub(super) fn delay(x: f64) -> f64 {
    x.powf(4.0) * 4790.0
}

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ADT",
    &[
        Parameter::new("Headroom", 0.5).linear(0.0, 1.272).unit("×"),
        Parameter::new("Delay A", 0.5)
            .curve(|x| delay(x) / 44.1)
            .unit("ms"),
        Parameter::new("Level A", 0.5).linear(-50.0, 50.0).unit("%"),
        Parameter::new("Delay B", 0.5)
            .curve(|x| delay(x) / 44.1)
            .unit("ms"),
        Parameter::new("Level B", 0.5).linear(-50.0, 50.0).unit("%"),
        Parameter::new("Output", 0.5)
            .curve(|x| (x * 200.0).min(100.0))
            .unit("%"),
    ],
);
