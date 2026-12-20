use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeCrackle",
    &[
        Parameter::percent("Filter", 0.5),
        Parameter::percent("Window", 0.5),
        Parameter::percent("Threshold", 0.5),
        Parameter::percent("Surface", 0.5),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(latency, 99);

// At unity ratio the original window has 200 frames less its two
// endpoints. Round each side of that span independently on the host.
pub(super) const HALF: u32 = 99;
pub(super) const MAX_SPAN: u32 = 2 * ((HALF * 192000 + 22050) / 44100);
pub(super) fn span(window: f64) -> u32 {
    ((window * 200.) as u32).saturating_sub(2).min(HALF * 2)
}

pub(super) fn latency(rate: f64) -> u32 {
    ((f64::from(span(1.) / 2) * airwindows_dsp::math::scale(rate)).round() as u32).min(MAX_SPAN / 2)
}
