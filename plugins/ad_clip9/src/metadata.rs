use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&["Boost", "Match", "ClipOnly"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ADClip9",
    "rsadct",
    &[
        Parameter::new("Boost", 0.0).linear(0.0, 18.0).unit("dB"),
        Parameter::new("Match", 0.0).linear(0.0, 18.0).unit("dB"),
        Parameter::new("Noise", 0.7),
        Parameter::new("Ceiling", 0.75),
        Parameter::new("Mode", 0.0).menu(MODES),
    ],
)
.with_latency(1);
