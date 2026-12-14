//! curve · Airwindows (MIT)
use crate::{
    linked::{curve::Curve, Stereo},
    Descriptor,
};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<Stereo<Curve>, _>("curve", "rscurv", &[]);
