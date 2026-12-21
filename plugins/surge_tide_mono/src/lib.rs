//! SurgeTideMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{
    Mono, Stereo,
    surge::{Tide, TidePair},
};

type Processor<T> = airwindows_dsp::ramp::Continuous<T, 3>;

airwindows_dsp::plugin!(
    paired,
    Processor<Mono<Tide>>,
    metadata::METADATA,
    Processor<Stereo<TidePair>>
);
