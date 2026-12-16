use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Ensemble",
    "rsensm",
    &[
        Parameter::new("Ensemble", 0.5)
            .curve(|x| (x * 46.0 + 2.9).floor())
            .unit("vox"),
        Parameter::new("Fullness", 0.0),
        Parameter::new("Brighten", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
