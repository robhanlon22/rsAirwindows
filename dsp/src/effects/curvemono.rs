//! curvemono · Airwindows (MIT)
use crate::{
    Descriptor,
    linked::{Mono, curve::Curve},
};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::mono::<Mono<Curve>, _>("curvemono", "rscrvm", &[]);
