//! DynamicsMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, MonoPair, classic::Classic};

type Processor<T> = airwindows_dsp::ramp::Continuous<T, 4, 0b1001>;

airwindows_dsp::plugin!(
    paired,
    Processor<Mono<Classic>>,
    metadata::METADATA,
    Processor<MonoPair<Classic>>
);
