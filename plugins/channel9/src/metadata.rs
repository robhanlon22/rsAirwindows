use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&["Neve", "API", "SSL", "TEAC", "Mackie"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Channel9",
    &[
        Parameter::new("Console Type", 0.0).menu(MODES),
        Parameter::new("Drive", 0.0).linear(0.0, 200.0).unit("%"),
        Parameter::new("Output", 1.0).decibels(),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
