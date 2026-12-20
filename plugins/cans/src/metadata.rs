use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu =
    Menu::new(&["Studio A", "Studio B", "Studio C", "Studio D", "Studio E"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Cans",
    &[
        Parameter::new("Room", 0.5).menu(MODES),
        Parameter::percent("Diffusion", 0.5),
        Parameter::percent("Damping", 0.5),
        Parameter::percent("Crossfeed", 0.5),
        Parameter::percent("Dry/Wet", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
