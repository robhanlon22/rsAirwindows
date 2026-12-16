use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "GlitchShifter",
    "rsglit",
    &[
        Parameter::new("Note", 0.5).curve(semitones).unit("semi"),
        Parameter::new("Trim", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tighten", 0.5),
        Parameter::new("Feedbck", 0.0),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

pub(super) fn semitones(normalized: f64) -> f64 {
    (normalized * 24.999).trunc() - 12.
}
