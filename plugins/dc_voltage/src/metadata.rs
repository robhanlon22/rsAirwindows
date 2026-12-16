use airwindows_dsp::{Metadata, Parameter};

pub(super) const VOLTAGE: Parameter = Parameter::new("Voltage", 0.5).linear(-1.0, 1.0);

pub(super) const METADATA: Metadata = Metadata::stereo("DCVoltage", "rsdcvo", &[VOLTAGE]);
