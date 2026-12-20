use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "GlitchShifter",
    &[
        Parameter::new("Note", 0.5)
            .curve(semitones)
            .unit("semitones"),
        Parameter::new("Trim", 0.5).linear(-1.0, 1.0),
        Parameter::percent("Tightness", 0.5),
        Parameter::percent("Feedback", 0.0),
        Parameter::percent("Dry/Wet", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);

pub(super) fn semitones(normalized: f64) -> f64 {
    (normalized * 24.999).trunc() - 12.
}
