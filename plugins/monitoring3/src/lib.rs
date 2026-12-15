//! Monitoring3 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Parameter,
    monitor::{MODES, Monitor},
    quantize::ShapedDark,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<Monitor<ShapedDark>, _>(
    "Monitoring3",
    "rsmonk",
    &[Parameter::new("Monitor", 0.0).menu(MODES)],
);
