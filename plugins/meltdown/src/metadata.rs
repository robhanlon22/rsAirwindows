use airwindows_dsp::{Metadata, Parameter};

// Upstream normalizes a whole callback at once. Choose a physical window
// matching the 256-frame comparison render and keep the audio at host rate.
pub(super) const WINDOW: u32 = 256;
pub(super) const HZ: f64 = 44_100.;

pub(super) fn latency(rate: f64) -> u32 {
    (rate * f64::from(WINDOW) / HZ).ceil() as u32
}

pub(super) const METADATA: Metadata =
    Metadata::stereo("Meltdown", &[Parameter::percent("Dry/Wet", 0.0)])
        .with_rate_dependent_latency(latency, WINDOW)
        .with_tail(latency);
