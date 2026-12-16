use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const CONSOLE_TYPES: Menu = Menu::new(&[
    "Retro Ch",
    "Retro Bs",
    "Sin() Ch",
    "aSin() Bs",
    "C6 Ch",
    "C6 Bs",
    "C7 Ch",
    "C7 Bs",
    "BShift Ch",
    "BShift Bs",
    "CZero Ch",
    "CZero Bs",
]);
pub(super) const IN_TRIM: Parameter = Parameter::new("InTrim", 0.5).linear(0.0, 2.0);
pub(super) const OUT_TRIM: Parameter = Parameter::new("OutTrim", 0.5).linear(0.0, 2.0);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "EveryConsole",
    "rsevcs",
    &[
        Parameter::new("ConType", 0.0).menu(CONSOLE_TYPES),
        IN_TRIM,
        OUT_TRIM,
    ],
);
