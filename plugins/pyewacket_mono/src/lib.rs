//! PyewacketMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, MonoPair, pyewacket::Pyewacket};

type Processor<T> = airwindows_dsp::ramp::Continuous<T, 3>;

airwindows_dsp::plugin!(
    paired,
    Processor<Mono<Pyewacket>>,
    metadata::METADATA,
    Processor<MonoPair<Pyewacket>>
);
