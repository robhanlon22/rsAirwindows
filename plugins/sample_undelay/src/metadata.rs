use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SampleUndelay",
    "rssapu",
    &[
        Parameter::new("ms", 0.5).curve(milliseconds).unit("ms"),
        Parameter::new("Samples", 0.0)
            .curve(samples)
            .unit("samples"),
        Parameter::new("Subsample", 0.0),
        Parameter::new("Inv/Wet", 1.0).linear(-1.0, 1.0),
    ],
)
.with_rate_dependent_latency(|rate| (0.05 * rate).floor() as u32, 2205);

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
