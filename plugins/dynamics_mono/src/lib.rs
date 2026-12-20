//! DynamicsMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, classic::Classic};

airwindows_dsp::plugin!(
    mono,
    airwindows_dsp::ramp::Continuous<Mono<Classic>, 4, 0b1001>,
    metadata::METADATA
);
