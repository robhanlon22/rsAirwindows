//! Monitoring2 · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    monitor::{MODES, Monitor},
    quantize::Dark32,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Monitor<Dark32>, _>(
    "Monitoring2",
    "rsmonj",
    &[Parameter::new("Monitor", 0.0).menu(MODES)],
);
