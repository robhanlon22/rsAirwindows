use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "Studio Tan 24-bit",
    "Dither Me Timbers 24-bit",
    "Not Just Another Dither 24-bit",
    "Studio Tan 16-bit",
    "Dither Me Timbers 16-bit",
    "Not Just Another Dither 16-bit",
]);

pub(super) const METADATA: Metadata =
    Metadata::stereo("StudioTan", &[Parameter::new("Quantizer", 0.0).menu(MODES)])
        .with_rate_dependent_latency(airwindows_dsp::raw_quantizer::latency, 1);
