//! StarChild2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::grain::Reflections;

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<
    airwindows_dsp::resample::Return<Reflections<true>, 3, 2, false>,
    3,
    0b100,
>;
