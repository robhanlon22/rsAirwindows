//! BiquadTriple · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters;

airwindows_dsp::plugin!(stereo, filters::classic::Cascaded<3>, metadata::METADATA);
