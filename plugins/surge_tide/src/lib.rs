//! SurgeTide · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, surge::Tide};

airwindows_dsp::plugin!(stereo, Stereo<Tide>, metadata::METADATA);
