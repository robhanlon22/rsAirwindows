//! SoftGateMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{
    Mono, Stereo,
    soft_gate::{SoftGate, SoftGatePair},
};

type Processor<T> = airwindows_dsp::ramp::Continuous<T, 3, 0b001>;

airwindows_dsp::plugin!(
    paired,
    Processor<Mono<SoftGate>>,
    metadata::METADATA,
    Processor<Stereo<SoftGatePair>>
);
