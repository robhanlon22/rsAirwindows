//! Monitoring · Airwindows (MIT)
use crate::{
    monitor::{Monitor, MODES},
    quantize::Benford,
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Monitor<Benford>, _>(
    "Monitoring",
    "rsmoni",
    &[Parameter::new("Monitor", 0.0).menu(MODES)],
);
