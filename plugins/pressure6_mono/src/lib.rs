//! Pressure6Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, MonoPair, pressure::Pressure6};

type Processor<T> = airwindows_dsp::ramp::Continuous<T, 2>;

airwindows_dsp::plugin!(
    paired,
    Processor<Mono<Pressure6>>,
    metadata::METADATA,
    Processor<MonoPair<Pressure6>>
);
