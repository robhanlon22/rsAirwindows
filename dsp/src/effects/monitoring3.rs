//! Monitoring3 · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    monitor::{MODES, Monitor},
    quantize::ShapedDark,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Monitor<ShapedDark>, _>(
    "Monitoring3",
    "rsmonk",
    &[Parameter::new("Monitor", 0.0).menu(MODES)],
);
