//! Pressure4Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, pressure::Pressure4};

airwindows_dsp::plugin!(mono, Mono<Pressure4>, metadata::METADATA);
