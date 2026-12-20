//! Pop3Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, MonoPair, pop::Pop};

type Processor<T> = airwindows_dsp::ramp::Continuous<T, 8, 0b00110011>;

airwindows_dsp::plugin!(
    paired,
    Processor<Mono<Pop>>,
    metadata::METADATA,
    Processor<MonoPair<Pop>>
);
