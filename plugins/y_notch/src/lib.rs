//! YNotch · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{Notch, y::Filter};

airwindows_dsp::plugin!(stereo, Filter<Notch, true>, metadata::METADATA);
