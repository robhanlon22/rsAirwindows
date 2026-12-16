//! Surge · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, surge::Surge};

airwindows_dsp::plugin!(stereo, Stereo<Surge>, metadata::METADATA);
