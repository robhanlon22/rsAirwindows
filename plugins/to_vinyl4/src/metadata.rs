use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ToVinyl4",
    "rstovb",
    &[
        Parameter::new("Mid HiP", 0.203419)
            .curve(|x| x * x * 290.0 + 10.0)
            .unit("Hz"),
        Parameter::new("SideHiP", 0.3424051)
            .curve(|x| x * x * 290.0 + 10.0)
            .unit("Hz"),
        Parameter::new("H Limit", 0.32),
        Parameter::new("Gv Wear", 0.064),
    ],
);
