//! Dynamics4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, dynamics::Dynamics4};

airwindows_dsp::plugin!(stereo, Stereo<Dynamics4>, metadata::METADATA);
