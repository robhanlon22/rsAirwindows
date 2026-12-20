use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&["3.196", "1.101", "0.707", "0.561", "0.506"]);

pub(super) const METADATA: Metadata =
    Metadata::stereo("UltrasonX", &[Parameter::new("Q", 0.5).menu(MODES)])
        .with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 47);
