//! Dynamics2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, dynamics::Dynamics2};

airwindows_dsp::plugin!(stereo, Stereo<Dynamics2>, metadata::METADATA);
