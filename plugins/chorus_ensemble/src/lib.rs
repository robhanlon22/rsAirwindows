//! ChorusEnsemble · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::delay::modulation::Chorus;

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<
    airwindows_dsp::resample::Calibrated<
        State,
        3,
        airwindows_dsp::delay::modulation::ChorusDirect,
        44100,
        airwindows_dsp::resample::Blend<2>,
    >,
    3,
    0b100,
>;

type State = Chorus<true>;
