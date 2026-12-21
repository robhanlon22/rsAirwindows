//! OrbitKickMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, MonoPair, orbit_kick::OrbitKick};

type Processor<T> = airwindows_dsp::ramp::Continuous<
    airwindows_dsp::resample::Calibrated<T, 6, OrbitKick>,
    6,
    0b100000,
>;

airwindows_dsp::plugin!(
    paired,
    Processor<Mono<OrbitKick>>,
    metadata::METADATA,
    Processor<MonoPair<OrbitKick>>
);
