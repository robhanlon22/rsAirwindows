//! Surge · Airwindows (MIT)
use crate::{
    linked::{surge::Surge, Stereo},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<Surge>, _>(
    "Surge",
    "rssrge",
    &[Parameter::new("Surge", 0.0), Parameter::new("Dry/Wet", 1.0)],
);
