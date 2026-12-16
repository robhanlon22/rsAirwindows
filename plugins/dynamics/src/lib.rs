//! Dynamics · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, classic::Classic};

airwindows_dsp::plugin!(stereo, Stereo<Classic>, metadata::METADATA);
