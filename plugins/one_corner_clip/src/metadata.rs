use airwindows_dsp::{Metadata, Parameter};

pub(super) const UNITY: f32 = 1.0 / 3.0;
pub(super) const DEFAULT_VOICING: f32 = 0.618;

pub(super) const METADATA: Metadata = Metadata::stereo(
    "OneCornerClip",
    "rscorn",
    &[
        Parameter::new("Input", UNITY).linear(-12.0, 24.0),
        Parameter::new("Pos Thr", 0.966).decibels(),
        Parameter::new("Neg Thr", 0.966).decibels(),
        Parameter::new("Voicing", DEFAULT_VOICING),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
