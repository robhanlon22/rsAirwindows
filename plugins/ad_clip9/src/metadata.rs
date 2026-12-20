use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&["Boost", "Match", "Clip Only"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ADClip9",
    &[
        Parameter::new("Boost", 0.0).linear(0.0, 18.0).unit("dB"),
        Parameter::new("Match Gain", 0.0)
            .linear(0.0, 18.0)
            .unit("dB"),
        Parameter::percent("Noise", 0.7),
        Parameter::percent("Ceiling", 0.75),
        Parameter::new("Mode", 0.0).menu(MODES),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::clip::lookahead_latency, 1);
