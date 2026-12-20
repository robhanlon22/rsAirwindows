//! ChorusEnsemble · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::delay::modulation::Chorus;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

type State = Chorus<true>;
