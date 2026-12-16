use airwindows_dsp::{Metadata, Parameter, tape::fatness};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "TapeDelay",
    "rstpdl",
    &[
        Parameter::new("Dry", 1.0),
        Parameter::new("Wet", 0.0),
        Parameter::new("Delay", 0.5),
        Parameter::new("Feedbak", 0.0),
        Parameter::new("Lean/Ft", 1.0).linear(-1.0, 1.0),
        Parameter::new("Depth", 0.0)
            .curve(fatness::tap_count)
            .unit("taps"),
    ],
);
