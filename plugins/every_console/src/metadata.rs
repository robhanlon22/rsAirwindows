use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const CONSOLE_TYPES: Menu = Menu::new(&[
    "Retro Channel",
    "Retro Bus",
    "Sine Channel",
    "Arcsine Bus",
    "Console6 Channel",
    "Console6 Bus",
    "Console7 Channel",
    "Console7 Bus",
    "Bit Shift Channel",
    "Bit Shift Bus",
    "Console0 Channel",
    "Console0 Bus",
]);
pub(super) const IN_TRIM: Parameter = Parameter::new("Input Trim", 0.5).linear(0.0, 2.0).unit("×");
pub(super) const OUT_TRIM: Parameter = Parameter::new("Output Trim", 0.5)
    .linear(0.0, 2.0)
    .unit("×");

pub(super) const METADATA: Metadata = Metadata::stereo(
    "EveryConsole",
    &[
        Parameter::new("Console Type", 0.0).menu(CONSOLE_TYPES),
        IN_TRIM,
        OUT_TRIM,
    ],
);
