//! Dynamics4Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, dynamics::Dynamics4};

airwindows_dsp::plugin!(
    mono,
    airwindows_dsp::ramp::Continuous<Mono<Dynamics4>, 4, 0b11>,
    metadata::METADATA
);
