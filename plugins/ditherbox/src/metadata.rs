use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "Truncate 16-bit",
    "Flat Dither 16-bit",
    "TPDF 16-bit",
    "Paul Dither 16-bit",
    "Double Paul 16-bit",
    "Tape Dither 16-bit",
    "High Gloss 16-bit",
    "Vinyl Dither 16-bit",
    "Spatialize 16-bit",
    "Naturalize 16-bit",
    "Not Just Another Dither 16-bit",
    "Truncate 24-bit",
    "Flat Dither 24-bit",
    "TPDF 24-bit",
    "Paul Dither 24-bit",
    "Double Paul 24-bit",
    "Tape Dither 24-bit",
    "High Gloss 24-bit",
    "Vinyl Dither 24-bit",
    "Spatialize 24-bit",
    "Naturalize 24-bit",
    "Not Just Another Dither 24-bit",
    "Slew Only",
    "Subs Only",
    "Noise Silhouette",
]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Ditherbox",
    &[Parameter::new("Dither Mode", 0.86).menu(MODES)],
);
