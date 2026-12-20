//! kStation · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::reverb::{Reverb, Room};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<State, 6, airwindows_dsp::resample::Linear<5>>;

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
