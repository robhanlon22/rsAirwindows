//! Monitoring2 · Airwindows (MIT)
use crate::{
    monitor::{Monitor, MODES},
    quantize::Dark32,
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Monitor<Dark32>, _>(
    "Monitoring2",
    "rsmonj",
    &[Parameter::new("Monitor", 0.0).menu(MODES)],
);
