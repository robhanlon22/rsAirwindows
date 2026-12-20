//! Dynamics3Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, dynamics::Dynamics3};

airwindows_dsp::plugin!(
    mono,
    airwindows_dsp::ramp::Continuous<
        Mono<Dynamics3>,
        4,
        0b1001,
        airwindows_dsp::ramp::Reversible<0b0001>,
    >,
    metadata::METADATA
);
