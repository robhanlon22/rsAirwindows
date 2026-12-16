//! YNotBandpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{Bandpass, y::Filter};

airwindows_dsp::plugin!(stereo, Filter<Bandpass, false>, metadata::METADATA);
