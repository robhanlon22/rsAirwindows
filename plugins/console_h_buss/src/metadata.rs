use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ConsoleHBuss",
    "rschpb",
    &[
        Parameter::new("High", 0.5).unit("eq"),
        Parameter::new("Mid", 0.5),
        Parameter::new("Low", 0.5),
        Parameter::new("Thresh", 1.0).unit("dyn"),
        Parameter::new("Lowpass", 1.0).unit("fltr"),
        Parameter::new("Hipass", 0.0),
        Parameter::new("Pan", 0.5),
        Parameter::new("Fader", 0.5),
    ],
);
