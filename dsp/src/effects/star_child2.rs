//! StarChild2 · Airwindows (MIT)
use crate::{grain::Reflections, Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Reflections<true>, _>(
    "StarChild2",
    "rsstas",
    &[
        Parameter::new("Sustain", 1.0),
        Parameter::new("Grain", 0.7),
        Parameter::new("Dry/Wet", 0.2),
    ],
);
