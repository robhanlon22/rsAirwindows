use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu =
    Menu::indexed(&["Dark", "Ten Nines", "TPDF", "PaulDither", "NJAD", "Bypass"]);

pub(super) const METADATA: Metadata = Metadata::mono(
    "MasteringMono",
    "rsmasm",
    &[
        Parameter::new("Glue", 0.0),
        Parameter::new("Scope", 0.5),
        Parameter::new("Skronk", 0.5),
        Parameter::new("Girth", 0.5),
        Parameter::new("Drive", 0.5),
        Parameter::new("Dither", 1.0).menu(MODES),
    ],
)
.with_latency(1);
