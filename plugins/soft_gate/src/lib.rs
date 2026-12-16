//! SoftGate · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, soft_gate::SoftGate};

airwindows_dsp::plugin!(stereo, Stereo<SoftGate>, metadata::METADATA);
