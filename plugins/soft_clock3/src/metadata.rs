use airwindows_dsp::{Metadata, Parameter, clock};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SoftClock3",
    "rssfc3",
    &[
        Parameter::new("Tempo", 0.2).curve(clock::tempo).unit("bpm"),
        Parameter::new("Count", 0.2).menu(clock::COUNTS),
        Parameter::new("Tuple", 0.2)
            .curve(clock::subdivision)
            .unit("th note"),
        Parameter::new("Triplet", 0.0).curve(triplet),
        Parameter::new("Flavor", 0.5),
    ],
);

// The original processor switches at half a scaled unit. Apply the
// threshold at control precision for both playback and the host readout.
pub(super) fn triplet(x: f64) -> f64 {
    if f64::from(x as f32) * 1.99 > 0.5 {
        1.0
    } else {
        0.0
    }
}
