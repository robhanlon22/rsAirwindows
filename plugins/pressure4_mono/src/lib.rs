//! Pressure4Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, MonoPair, pressure::Pressure4};

type Processor<T> = airwindows_dsp::ramp::Continuous<T, 4>;

airwindows_dsp::plugin!(
    paired,
    Processor<Mono<Pressure4>>,
    metadata::METADATA,
    Processor<MonoPair<Pressure4>>
);
