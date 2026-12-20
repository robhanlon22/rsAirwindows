//! Dynamics2Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, dynamics::Dynamics2};

airwindows_dsp::plugin!(
    mono,
    airwindows_dsp::ramp::Continuous<Mono<Dynamics2>, 4>,
    metadata::METADATA
);
