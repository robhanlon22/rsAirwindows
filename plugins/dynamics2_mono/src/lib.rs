//! Dynamics2Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, MonoPair, dynamics::Dynamics2};

type Processor<T> = airwindows_dsp::ramp::Continuous<T, 4>;

airwindows_dsp::plugin!(
    paired,
    Processor<Mono<Dynamics2>>,
    metadata::METADATA,
    Processor<MonoPair<Dynamics2>>
);
