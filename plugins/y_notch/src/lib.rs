//! YNotch · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{Notch, y};

airwindows_dsp::plugin!(stereo, y::Smoothed<Notch>, metadata::METADATA);
