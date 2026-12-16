use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu =
    Menu::new(&["Syn Hat", "Electro", "Dense", "606 St", "808 St", "909 St"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ElectroHat",
    "rselec",
    &[
        Parameter::new("HiHat", 0.0).menu(MODES),
        Parameter::new("Trim", 0.5),
        Parameter::new("Bright", 1.0),
        Parameter::new("Output", 0.1),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
