//! SurgeTideMono · Airwindows (MIT)
use crate::{
    linked::{surge::Tide, Mono},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Tide>, _>(
    "SurgeTideMono",
    "rssurm",
    &[
        Parameter::new("Surge Node", 0.5),
        Parameter::new("Surge Rate", 0.3),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
