//! BiquadOneHalf · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters;

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<filters::classic::Interleaved, 4, 0b1000>, metadata::METADATA);
