//! Gatelope · Airwindows (MIT)
use crate::{Descriptor, Parameter, gate::Gatelope};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<Gatelope, _>(
    "Gatelope",
    "rsgtlp",
    &[
        Parameter::new("Thresh", 0.0),
        Parameter::new("TrebSus", 1.0),
        Parameter::new("BassSus", 0.5),
        Parameter::new("AttackS", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
