use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "4.466", "1.514", "0.940", "0.707", "0.591", "0.530", "0.503",
]);

pub(super) const METADATA: Metadata =
    Metadata::stereo("HypersonX", &[Parameter::new("Q", 0.5).menu(MODES)])
        .with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 48);
