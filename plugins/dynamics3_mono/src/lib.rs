//! Dynamics3Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, MonoPair, dynamics::Dynamics3};

type Processor<T> =
    airwindows_dsp::ramp::Continuous<T, 4, 0b1001, airwindows_dsp::ramp::Reversible<0b0001>>;

airwindows_dsp::plugin!(
    paired,
    Processor<Mono<Dynamics3>>,
    metadata::METADATA,
    Processor<MonoPair<Dynamics3>>
);
