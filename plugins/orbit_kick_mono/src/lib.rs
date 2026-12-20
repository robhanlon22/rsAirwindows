//! OrbitKickMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, orbit_kick::OrbitKick};

airwindows_dsp::plugin!(
    mono,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Calibrated<Mono<OrbitKick>, 6, OrbitKick>,
        6,
        0b100000,
    >,
    metadata::METADATA
);
