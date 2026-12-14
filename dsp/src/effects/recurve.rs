//! Recurve · Airwindows (MIT)
use crate::{
    linked::{curve::Recurve, Stereo},
    Descriptor,
};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<Stereo<Recurve>, _>("Recurve", "rsrecr", &[]);
