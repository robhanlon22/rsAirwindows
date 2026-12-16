//! Dynamics3Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, dynamics::Dynamics3};

airwindows_dsp::plugin!(mono, Mono<Dynamics3>, metadata::METADATA);
