//! kGuitarHall · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::reverb;

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<State, 5, airwindows_dsp::reverb::Squared<4>>;

type State = reverb::hall::Hall<GuitarHall>;
struct GuitarHall;
impl reverb::hall::Profile for GuitarHall {
    const LENGTHS: [[usize; 5]; 5] = [
        [543, 402, 793, 223, 849],
        [886, 480, 658, 389, 90],
        [745, 31, 62, 717, 874],
        [24, 846, 270, 911, 641],
        [11, 800, 840, 267, 870],
    ];
    const INPUT_BASS: f64 = 0.0019;
    const FEEDBACK_FILTER: f64 = 0.22;
    const OUTPUT_FILTER: f64 = 0.19;
    const EXTRA_FILTER: bool = false;
    const BOOST_BASS: bool = false;
}
