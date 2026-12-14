//! OrbitKickMono · Airwindows (MIT)
use crate::{
    linked::{orbit_kick::OrbitKick, Mono},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<OrbitKick>, _>(
    "OrbitKickMono",
    "rsorbm",
    &[
        Parameter::new("Drop", 0.5),
        Parameter::new("Shape", 0.5),
        Parameter::new("Start", 0.5),
        Parameter::new("Finish", 0.5),
        Parameter::new("Threshold", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
