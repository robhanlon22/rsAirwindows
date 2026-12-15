//! kAlienSpaceship · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor,
    reverb::{Reverb, Room},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kAlienSpaceship",
    "rskals",
    &airwindows_dsp::reverb::positioned(0.5, 0.5),
);

type State = Reverb<Spaceship>;
struct Spaceship;
impl Room for Spaceship {
    const LENGTHS: [[usize; 6]; 6] = [
        [1498, 82, 631, 762, 1241, 79],
        [821, 1315, 2261, 2029, 108, 2712],
        [305, 671, 13, 913, 1999, 600],
        [826, 3376, 969, 2639, 915, 1173],
        [1345, 4370, 4367, 2549, 227, 696],
        [1332, 1503, 627, 322, 451, 2706],
    ];
    const FILTER_EARLY: bool = true;
}
