use airwindows_dsp::{Metadata, Parameter};

pub(super) const UNITY: f32 = 1.0 / 3.0;
pub(super) const DEFAULT_VOICING: f32 = 0.618;

pub(super) const METADATA: Metadata = Metadata::stereo(
    "OneCornerClip",
    &[
        Parameter::new("Input Gain", UNITY)
            .linear(-12.0, 24.0)
            .unit("dB"),
        Parameter::new("Positive Threshold", 0.966)
            .short("Pos Threshold")
            .decibels(),
        Parameter::new("Negative Threshold", 0.966)
            .short("Neg Threshold")
            .decibels(),
        Parameter::percent("Voicing", DEFAULT_VOICING),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
