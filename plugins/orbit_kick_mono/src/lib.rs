//! OrbitKickMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, orbit_kick::OrbitKick};

airwindows_dsp::plugin!(mono, Mono<OrbitKick>, metadata::METADATA);
