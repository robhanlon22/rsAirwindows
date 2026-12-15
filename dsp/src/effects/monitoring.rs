//! Monitoring · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    monitor::{MODES, Monitor},
    quantize::Benford,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Monitor<Benford>, _>(
    "Monitoring",
    "rsmoni",
    &[Parameter::new("Monitor", 0.0).menu(MODES)],
);
