//! kStation · Airwindows (MIT)
use crate::{
    reverb::{Reverb, Room},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kStation",
    "rsksta",
    &[
        Parameter::new("Regen", 0.5),
        Parameter::new("Derez", 0.5),
        Parameter::new("Filter", 0.5),
        Parameter::new("EarlyRF", 0.5),
        Parameter::new("Positin", 0.9),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

type State = Reverb<Station>;
struct Station;
impl Room for Station {
    const LENGTHS: [[usize; 6]; 6] = [
        [118, 27, 38, 139, 750, 32],
        [285, 36, 206, 517, 72, 650],
        [43, 59, 816, 787, 73, 91],
        [34, 9, 656, 445, 6, 47],
        [91, 48, 91, 8, 636, 41],
        [432, 30, 293, 7, 115, 624],
    ];
    const REGEN_EXPONENT: f64 = 2.0;
}
