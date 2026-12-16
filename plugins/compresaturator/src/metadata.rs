use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Compresaturator",
    "rscmsr",
    &[
        Parameter::new("Drive", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Clamp", 0.5).linear(0.0, 100.0).unit("%"),
        Parameter::new("Expand", 0.5)
            .curve(|x| expansion_samples(x as f32) as f64)
            .unit("sa"),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

pub(super) const MAX_EXPAND: usize = 5000;

// The control is evaluated in float before truncation on both paths.
pub(super) fn expansion_samples(control: f32) -> usize {
    ((control * control * MAX_EXPAND as f32) as usize).max(50)
}
