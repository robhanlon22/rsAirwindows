use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PitchNasty",
    &[
        Parameter::new("Note", 0.0)
            .curve(|x| f64::from((x as f32 * 24.0).trunc()) - 12.0)
            .unit("semitones"),
        Parameter::new("Bend", 0.0)
            .linear(-12.0, 12.0)
            .unit("semitones"),
        Parameter::new("Grind", 0.25)
            .curve(|x| f64::from((x as f32 * 72.0).trunc()) - 36.0)
            .unit("semitones"),
        Parameter::percent("Feedback", 0.0),
        Parameter::new("Output", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
