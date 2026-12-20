use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&["Out of Phase", "In Phase"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "NodeDither",
    &[
        Parameter::new("Node", 0.04)
            .curve(|x| f64::from((x as f32 * 100.0).floor().max(1.)) / 44.1)
            .unit("ms"),
        Parameter::new("Phase", 0.0).menu(MODES),
    ],
);
