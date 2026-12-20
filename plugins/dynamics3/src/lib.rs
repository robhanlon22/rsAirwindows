//! Dynamics3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, dynamics::Dynamics3};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<
        Stereo<Dynamics3>,
        4,
        0b1001,
        airwindows_dsp::ramp::Reversible<0b0001>,
    >,
    metadata::METADATA
);
