//! PyewacketMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, pyewacket::Pyewacket};

airwindows_dsp::plugin!(
    mono,
    airwindows_dsp::ramp::Continuous<Mono<Pyewacket>, 3>,
    metadata::METADATA
);
