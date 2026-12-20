use airwindows_dsp::{Metadata, Parameter, tape::fatness};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "TapeFat",
    &[
        Parameter::new("Lean/Fat", 1.0).linear(-1.0, 1.0),
        Parameter::new("Depth", 0.0)
            .curve(fatness::tap_count)
            .unit("taps"),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
