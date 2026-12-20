//! Dynamics4Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, MonoPair, dynamics::Dynamics4};

type Processor<T> = airwindows_dsp::ramp::Continuous<T, 4, 0b11>;

airwindows_dsp::plugin!(
    paired,
    Processor<Mono<Dynamics4>>,
    metadata::METADATA,
    Processor<MonoPair<Dynamics4>>
);
