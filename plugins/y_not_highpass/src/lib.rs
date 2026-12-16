//! YNotHighpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{Highpass, y::Filter};

airwindows_dsp::plugin!(stereo, Filter<Highpass, false>, metadata::METADATA);
