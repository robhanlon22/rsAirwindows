//! YNotNotch · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{Notch, y};

airwindows_dsp::plugin!(stereo, y::Immediate<Notch>, metadata::METADATA);
