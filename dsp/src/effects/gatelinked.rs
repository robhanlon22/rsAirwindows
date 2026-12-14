//! Gatelinked · Airwindows (MIT)
use crate::{gate::Linked, Descriptor, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Linked, _>(
    "Gatelinked",
    "rsgtll",
    &[
        Parameter::new("Threshold", 0.0),
        Parameter::new("Treble Sustain", 1.0),
        Parameter::new("Bass Sustain", 0.5),
        Parameter::new("Attack Speed", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
