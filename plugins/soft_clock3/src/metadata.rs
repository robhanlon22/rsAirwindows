use airwindows_dsp::{Menu, Metadata, Parameter, clock};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "SoftClock3",
    &[
        Parameter::new("Tempo", 0.2).curve(clock::tempo).unit("BPM"),
        Parameter::new("Pattern", 0.2).menu(clock::COUNTS),
        Parameter::new("Subdivision", 0.2)
            .curve(clock::pulses_per_beat)
            .unit("pulses/beat"),
        Parameter::new("Triplet", 0.0).menu(Menu::with_selector(&["Off", "On"], |x, _| {
            triplet(x) as usize
        })),
        Parameter::percent("Flavor", 0.5),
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
