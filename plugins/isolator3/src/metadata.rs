use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Isolator3",
    "rsison",
    &[Parameter::new("Iso", 0.5), Parameter::new("Q", 0.0)],
)
.with_latency(1);
