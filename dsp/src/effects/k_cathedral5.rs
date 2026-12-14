//! kCathedral5 · Airwindows (MIT)
use crate::{
    reverb::{Reverb, Room},
    Descriptor, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kCathedral5",
    "rskct5",
    &[
        Parameter::new("Regen", 0.5),
        Parameter::new("Derez", 0.5),
        Parameter::new("Filter", 0.24),
        Parameter::new("EarlyRF", 0.5),
        Parameter::new("Positin", 0.5),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

type State = Reverb<Cathedral>;
struct Cathedral;
impl Room for Cathedral {
    const LENGTHS: [[usize; 6]; 6] = [
        [2392, 710, 35, 396, 2395, 81],
        [20, 2432, 1031, 529, 921, 116],
        [1961, 747, 160, 231, 820, 493],
        [188, 412, 1364, 43, 206, 855],
        [216, 1735, 53, 1468, 1272, 1683],
        [1287, 8, 14, 1552, 88, 914],
    ];
}
