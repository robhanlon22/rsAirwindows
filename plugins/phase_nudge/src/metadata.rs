use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PhaseNudge",
    "rspsng",
    &[
        Parameter::new("Phase Nudge", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
