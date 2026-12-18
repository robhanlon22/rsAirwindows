use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PhaseNudge",
    &[
        Parameter::percent("Phase Nudge", 0.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
