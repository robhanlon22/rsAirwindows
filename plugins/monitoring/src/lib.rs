//! Monitoring · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    monitor::{MODES, Monitor},
    quantize::Benford,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Monitor<Benford>, _>(
    "Monitoring",
    "rsmoni",
    &[Parameter::new("Monitor", 0.0).menu(MODES)],
);
