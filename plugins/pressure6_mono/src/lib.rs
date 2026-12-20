//! Pressure6Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, pressure::Pressure6};

airwindows_dsp::plugin!(
    mono,
    airwindows_dsp::ramp::Continuous<Mono<Pressure6>, 2>,
    metadata::METADATA
);
