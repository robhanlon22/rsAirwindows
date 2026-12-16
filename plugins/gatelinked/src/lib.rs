//! Gatelinked · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::gate::Linked;

airwindows_dsp::plugin!(stereo, Linked, metadata::METADATA);
