use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "HPStack", "Vintage", "Boutiqe", "Large C", "Small C", "BassAmp",
]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Cabs",
    "rskabz",
    &[
        Parameter::new("CabType", 0.0).menu(MODES),
        Parameter::new("Intense", 0.66),
        Parameter::new("Rm Loud", 0.33),
        Parameter::new("CabSize", 0.66),
        Parameter::new("OffAxis", 0.33),
        Parameter::new("Output", 0.5),
    ],
);
