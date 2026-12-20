use airwindows_dsp::{Metadata, console::x};

pub(super) const METADATA: Metadata = Metadata::stereo("ConsoleXChannel", &x::PARAMETERS)
    .with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 48);
