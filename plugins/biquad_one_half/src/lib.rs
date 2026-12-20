//! BiquadOneHalf · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::classic::HalfRate;

airwindows_dsp::plugin!(stereo, HalfRate, metadata::METADATA);
