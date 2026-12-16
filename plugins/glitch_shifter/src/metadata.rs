use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "GlitchShifter",
    "rsglit",
    &[
        Parameter::new("Note", 0.5)
            .curve(|x| (x * 24.999).trunc() - 12.0)
            .unit("semi"),
        Parameter::new("Trim", 0.5).linear(-1.0, 1.0),
        Parameter::new("Tighten", 0.5),
        Parameter::new("Feedbck", 0.0),
        Parameter::new("Dry/Wet", 0.5),
    ],
);
