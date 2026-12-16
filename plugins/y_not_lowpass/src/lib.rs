//! YNotLowpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{Lowpass, y::Filter};

airwindows_dsp::plugin!(stereo, Filter<Lowpass, false>, metadata::METADATA);
