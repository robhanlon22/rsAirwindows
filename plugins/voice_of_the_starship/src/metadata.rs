use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "VoiceOfTheStarship",
    "rsvots",
    &[
        Parameter::new("Filter", 0.5),
        Parameter::new("Algrthm", 0.0).curve(|x| (x * 16.9).floor()),
    ],
);
