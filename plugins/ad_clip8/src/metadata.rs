use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "Normal",
    "Gain Match",
    "Clip Only",
    "Afterburner",
    "Explode",
    "Nuke",
    "Apocalypse",
    "Apotheosis",
]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ADClip8",
    &[
        Parameter::new("Boost", 0.0).linear(0.0, 18.0).unit("dB"),
        Parameter::percent("Ceiling", 0.883),
        Parameter::new("Mode", 0.0).menu(MODES),
    ],
)
.with_latency(6);
