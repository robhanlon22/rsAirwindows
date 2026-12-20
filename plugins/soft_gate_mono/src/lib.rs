//! SoftGateMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, soft_gate::SoftGate};

airwindows_dsp::plugin!(
    mono,
    airwindows_dsp::ramp::Continuous<Mono<SoftGate>, 3, 0b001>,
    metadata::METADATA
);
