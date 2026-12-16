//! Pop3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, pop::Pop};

airwindows_dsp::plugin!(stereo, Stereo<Pop>, metadata::METADATA);
