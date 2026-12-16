//! Dynamics2Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, dynamics::Dynamics2};

airwindows_dsp::plugin!(mono, Mono<Dynamics2>, metadata::METADATA);
