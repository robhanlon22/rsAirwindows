//! Pyewacket · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, pyewacket::Pyewacket};

airwindows_dsp::plugin!(stereo, Stereo<Pyewacket>, metadata::METADATA);
