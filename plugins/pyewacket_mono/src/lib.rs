//! PyewacketMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Mono, pyewacket::Pyewacket};

airwindows_dsp::plugin!(mono, Mono<Pyewacket>, metadata::METADATA);
