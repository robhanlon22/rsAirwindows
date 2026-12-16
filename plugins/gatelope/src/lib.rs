//! Gatelope · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::gate::Gatelope;

airwindows_dsp::plugin!(stereo, Gatelope, metadata::METADATA);
