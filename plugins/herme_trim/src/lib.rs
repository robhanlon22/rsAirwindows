//! HermeTrim · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::routing;

airwindows_dsp::plugin!(stereo, routing::Trim<3>, metadata::METADATA);
