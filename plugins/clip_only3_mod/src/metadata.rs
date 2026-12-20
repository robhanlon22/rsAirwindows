use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MOVING: Menu =
    Menu::with_selector(&["Off", "On"], |value, _| usize::from(value >= 0.5));
pub(super) const METADATA: Metadata = Metadata::stereo(
    "ClipOnly3Mod",
    &[Parameter::new("Moving Ceiling", 0.0).menu(MOVING)],
)
.variant_of("ClipOnly3")
.with_rate_dependent_latency(airwindows_dsp::clip::lookahead_latency, 1);
