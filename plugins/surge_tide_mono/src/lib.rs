//! SurgeTideMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, surge::Tide};

airwindows_dsp::plugin!(
    mono,
    airwindows_dsp::ramp::Continuous<Mono<Tide>, 3>,
    metadata::METADATA
);
