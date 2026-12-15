//! kStation · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor,
    reverb::{Reverb, Room},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kStation",
    "rsksta",
    &airwindows_dsp::reverb::positioned(0.5, 0.9),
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
