//! Pop3Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, pop::Pop};

airwindows_dsp::plugin!(mono, Mono<Pop>, metadata::METADATA);
