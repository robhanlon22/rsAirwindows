//! OrbitKick · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, orbit_kick::OrbitKick};

airwindows_dsp::plugin!(stereo, Stereo<OrbitKick>, metadata::METADATA);
