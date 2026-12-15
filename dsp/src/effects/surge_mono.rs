//! SurgeMono · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    linked::{Mono, surge::Surge},
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Surge>, _>(
    "SurgeMono",
    "rssrgm",
    &[Parameter::new("Surge", 0.0), Parameter::new("Dry/Wet", 1.0)],
);
