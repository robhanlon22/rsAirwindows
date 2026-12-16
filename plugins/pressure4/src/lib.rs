//! Pressure4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, pressure::Pressure4};

airwindows_dsp::plugin!(stereo, Stereo<Pressure4>, metadata::METADATA);
