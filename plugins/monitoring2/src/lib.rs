//! Monitoring2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    monitor::{MODES, Monitor},
    quantize::Dark32,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Monitor<Dark32>, _>(
    "Monitoring2",
    "rsmonj",
    &[Parameter::new("Monitor", 0.0).menu(MODES)],
);
