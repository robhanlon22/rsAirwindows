use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SampleUndelay",
    &[
        Parameter::new("Coarse Delay", 0.5)
            .curve(milliseconds)
            .unit("ms"),
        Parameter::new("Fine Delay", 0.0)
            .curve(samples)
            .unit("samples"),
        Parameter::new("Fractional Delay", 0.0)
            .short("Fraction")
            .unit("samples"),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
)
.with_rate_dependent_latency(compensation, 2205)
.with_tail(|rate| (rate / 10.).ceil() as u32 + 101);

// Multiply the integer milliseconds before dividing. Converting via
// 44.1 kHz can put a whole-frame delay one ulp below the next integer.
pub(super) fn delay_frames(rate: f64, ms: f64) -> f64 {
    (50. + ms) * rate / 1000.
}

pub(super) fn compensation(rate: f64) -> u32 {
    delay_frames(rate, 0.).floor() as u32
}

// AU indexed controls round after both the normalized and physical
// values have passed through Float32. Text edits must use the same bins.
pub(super) fn milliseconds(x: f64) -> f64 {
    let ms = (f64::from(x as f32) * 100.0 - 50.0) as f32;
    (f64::from(ms) + 0.5).floor()
}

pub(super) fn samples(x: f64) -> f64 {
    let fine = (f64::from(x as f32) * 100.0) as f32;
    (f64::from(fine) + 0.5).floor()
}
