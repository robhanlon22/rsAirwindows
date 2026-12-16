//! Dynamics3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, dynamics::Dynamics3};

airwindows_dsp::plugin!(stereo, Stereo<Dynamics3>, metadata::METADATA);
