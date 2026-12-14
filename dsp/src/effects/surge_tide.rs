//! SurgeTide · Airwindows (MIT)
use crate::{
    linked::{surge::Tide, Stereo},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<Tide>, _>(
    "SurgeTide",
    "rssurg",
    &[
        Parameter::new("SurgeNode", 0.5),
        Parameter::new("SurgeRate", 0.3),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
