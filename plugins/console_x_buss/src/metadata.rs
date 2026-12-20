use airwindows_dsp::{Metadata, console::x};

pub(super) const METADATA: Metadata = Metadata::stereo("ConsoleXBuss", &x::PARAMETERS)
    .with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 48);
