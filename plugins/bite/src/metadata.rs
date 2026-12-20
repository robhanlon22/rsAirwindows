use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Bite",
    &[
        Parameter::new("Bite", 0.5).linear(-1.0, 1.0),
        Parameter::new("Output Level", 1.0).decibels(),
    ],
)
.with_rate_dependent_latency(latency, 4);

// Use the next whole host frame for the center, so both symmetric
// flanks are causal and the reported latency is exact.
pub(super) fn latency(rate: f64) -> u32 {
    (4. * airwindows_dsp::math::scale(rate)).ceil() as u32
}
