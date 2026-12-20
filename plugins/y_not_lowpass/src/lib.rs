//! YNotLowpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{Lowpass, y};

airwindows_dsp::plugin!(stereo, y::Immediate<Lowpass>, metadata::METADATA);
