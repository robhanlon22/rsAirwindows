use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "Trunc 16",
    "Flat 16",
    "TPDF 16",
    "Paul 16",
    "DbPaul 16",
    "Tape 16",
    "HiGloss 16",
    "Vinyl 16",
    "Spatial 16",
    "Natural 16",
    "NJAD 16",
    "Trunc 24",
    "Flat 24",
    "TPDF 24",
    "Paul 24",
    "DbPaul 24",
    "Tape 24",
    "HiGloss 24",
    "Vinyl 24",
    "Spatial 24",
    "Natural 24",
    "NJAD 24",
    "SlewOnly",
    "SubsOnly",
    "Silhouette",
]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Ditherbox",
    "rsdith",
    &[Parameter::new("Type", 0.86).menu(MODES)],
);
