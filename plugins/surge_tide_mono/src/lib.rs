//! SurgeTideMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, surge::Tide};

airwindows_dsp::plugin!(mono, Mono<Tide>, metadata::METADATA);
