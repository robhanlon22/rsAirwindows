//! curvemono · Airwindows (MIT)
use crate::{
    linked::{curve::Curve, Mono},
    Descriptor,
};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::mono::<Mono<Curve>, _>("curvemono", "rscrvm", &[]);
