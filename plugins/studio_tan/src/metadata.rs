use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu =
    Menu::new(&["ST 24", "DMT 24", "NJAD 24", "ST 16", "DMT 16", "NJAD 16"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "StudioTan",
    "rsstan",
    &[Parameter::new("Quantzr", 0.0).menu(MODES)],
)
.with_latency(1);
