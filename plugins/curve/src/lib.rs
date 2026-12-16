//! curve · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, curve::Curve};

airwindows_dsp::plugin!(stereo, Stereo<Curve>, metadata::METADATA);
