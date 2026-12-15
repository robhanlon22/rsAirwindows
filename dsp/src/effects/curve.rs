//! curve · Airwindows (MIT)
use crate::{
    Descriptor,
    linked::{Stereo, curve::Curve},
};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<Stereo<Curve>, _>("curve", "rscurv", &[]);
