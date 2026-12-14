//! Monitoring3 · Airwindows (MIT)
use crate::{
    monitor::{Monitor, MODES},
    quantize::ShapedDark,
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Monitor<ShapedDark>, _>(
    "Monitoring3",
    "rsmonk",
    &[Parameter::new("Monitor", 0.0).menu(MODES)],
);
