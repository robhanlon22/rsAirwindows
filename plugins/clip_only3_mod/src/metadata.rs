use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MOVING: Menu =
    Menu::with_selector(&["Off", "On"], |value, _| usize::from(value >= 0.5));
// At the highest supported host rate (192 kHz) the delay is four frames.
pub(super) const MAX_DELAY: usize = 4;

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ClipOnly3Mod",
    "rsC3md",
    &[Parameter::new("Moving Ceiling", 0.0).menu(MOVING)],
)
.variant_of("ClipOnly3")
.with_rate_dependent_latency(latency, 1);

pub(super) fn latency(rate: f64) -> u32 {
    ((rate / 44_100.0) as u32).clamp(1, MAX_DELAY as u32)
}
