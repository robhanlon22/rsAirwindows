use airwindows_dsp::{Metadata, Parameter, monitor::MODES};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Monitoring3",
    "rsmonk",
    &[Parameter::new("Monitor", 0.0).menu(MODES)],
);
