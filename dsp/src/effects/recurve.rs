//! Recurve · Airwindows (MIT)
use crate::{
    Descriptor,
    linked::{Stereo, curve::Recurve},
};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<Stereo<Recurve>, _>("Recurve", "rsrecr", &[]);
