//! OrbitKick · Airwindows (MIT)
use crate::{
    Descriptor, Parameter,
    linked::{Stereo, orbit_kick::OrbitKick},
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Stereo<OrbitKick>, _>(
    "OrbitKick",
    "rsorbt",
    &[
        Parameter::new("Drop", 0.5),
        Parameter::new("Shape", 0.5),
        Parameter::new("Start", 0.5),
        Parameter::new("Finish", 0.5),
        Parameter::new("Thresh", 0.5),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
