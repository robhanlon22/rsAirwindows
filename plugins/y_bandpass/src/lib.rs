//! YBandpass · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::{Bandpass, y};

airwindows_dsp::plugin!(stereo, y::Smoothed<Bandpass>, metadata::METADATA);
