//! DynamicsMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, classic::Classic};

airwindows_dsp::plugin!(mono, Mono<Classic>, metadata::METADATA);
