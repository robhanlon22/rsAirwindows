use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Gatelinked",
    &[
        Parameter::percent("Threshold", 0.0),
        Parameter::percent("Treble Sustain", 1.0),
        Parameter::percent("Bass Sustain", 0.5),
        Parameter::percent("Attack Speed", 0.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
);
