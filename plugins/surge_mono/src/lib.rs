//! SurgeMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{
    Mono, Stereo,
    surge::{Surge, SurgePair},
};

type Processor<T> = airwindows_dsp::ramp::Continuous<T, 2>;

airwindows_dsp::plugin!(
    paired,
    Processor<Mono<Surge>>,
    metadata::METADATA,
    Processor<Stereo<SurgePair>>
);
