//! Pop3Mono · Airwindows (MIT)
use crate::{
    linked::{pop::Pop, Mono},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::mono::<Mono<Pop>, _>(
    "Pop3Mono",
    "rspope",
    &[
        Parameter::new("Thresld", 1.0),
        Parameter::new("C Ratio", 0.5),
        Parameter::new("C Atk", 0.5),
        Parameter::new("C Rls", 0.5),
        Parameter::new("Thresld", 0.0),
        Parameter::new("G Ratio", 0.5),
        Parameter::new("G Sust", 0.5),
        Parameter::new("G Rls", 0.5),
    ],
);
