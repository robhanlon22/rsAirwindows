//! DynamicsMono · Airwindows (MIT)
use crate::{
    linked::{classic::Classic, Mono},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Classic>, _>(
    "DynamicsMono",
    "rsdynn",
    &[
        Parameter::new("Comp", 0.0),
        Parameter::new("Speed", 0.5),
        Parameter::new("Gate", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
