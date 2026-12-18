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

// The original span uses a 200-frame window at 44.1 kHz, minus two
// endpoints. At the 192 kHz host limit this needs 868 frames of history.
pub(super) const MAX_SPAN: u32 = 868;
pub(super) fn span(rate: f64, window: f64) -> u32 {
    let width = 200. * airwindows_dsp::math::scale(rate);
    ((window * width) as u32).saturating_sub(2).min(MAX_SPAN)
}

pub(super) fn latency(rate: f64) -> u32 {
    span(rate, 1.0).div_ceil(2)
}
