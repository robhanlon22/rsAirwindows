//! YNotHighpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{Highpass, y};

airwindows_dsp::plugin!(stereo, y::Immediate<Highpass>, metadata::METADATA);
