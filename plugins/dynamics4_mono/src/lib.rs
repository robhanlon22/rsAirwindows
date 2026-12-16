//! Dynamics4Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, dynamics::Dynamics4};

airwindows_dsp::plugin!(mono, Mono<Dynamics4>, metadata::METADATA);
