use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PitchNasty",
    "rspitn",
    &[
        Parameter::new("Note", 0.0).curve(|x| (x * 24.0).trunc() - 12.0),
        Parameter::new("Bend", 0.0).linear(-12.0, 12.0),
        Parameter::new("Grind", 0.25).curve(|x| (x * 72.0).trunc() - 36.0),
        Parameter::new("Feedbck", 0.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
