//! SurgeMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, surge::Surge};

airwindows_dsp::plugin!(mono, Mono<Surge>, metadata::METADATA);
