use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&["Bypass", "Up Front", "Sit Back", "Hallway"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "CansAW",
    &[Parameter::new("Seat Position", 0.2).menu(MODES)],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
