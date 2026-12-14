//! SurgeMono · Airwindows (MIT)
use crate::{
    linked::{surge::Surge, Mono},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Surge>, _>(
    "SurgeMono",
    "rssrgm",
    &[Parameter::new("Surge", 0.0), Parameter::new("Dry/Wet", 1.0)],
);
