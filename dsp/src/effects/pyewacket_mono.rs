//! PyewacketMono · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    linked::{Mono, pyewacket::Pyewacket},
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Pyewacket>, _>(
    "PyewacketMono",
    "rspyem",
    &[
        Parameter::new("Input Gain", 0.5).linear(-12.0, 12.0),
        Parameter::new("Release", 0.5),
        Parameter::new("Output Gain", 0.5).linear(-12.0, 12.0),
    ],
);
