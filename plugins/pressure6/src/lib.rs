//! Pressure6 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, pressure::Pressure6};

airwindows_dsp::plugin!(stereo, Stereo<Pressure6>, metadata::METADATA);
