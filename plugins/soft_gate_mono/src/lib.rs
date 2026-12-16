//! SoftGateMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, soft_gate::SoftGate};

airwindows_dsp::plugin!(mono, Mono<SoftGate>, metadata::METADATA);
