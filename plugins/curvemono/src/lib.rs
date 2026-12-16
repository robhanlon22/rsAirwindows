//! curvemono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, curve::Curve};

airwindows_dsp::plugin!(mono, Mono<Curve>, metadata::METADATA);
