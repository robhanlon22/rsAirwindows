//! OrbitKickMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, orbit_kick::OrbitKick};

airwindows_dsp::plugin!(
    mono,
    airwindows_dsp::ramp::Continuous<Mono<OrbitKick>, 6, 0b100000>,
    metadata::METADATA
);
