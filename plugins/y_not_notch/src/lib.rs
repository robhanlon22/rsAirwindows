//! YNotNotch · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{Notch, y::Filter};

airwindows_dsp::plugin!(stereo, Filter<Notch, false>, metadata::METADATA);
