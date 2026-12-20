//! BiquadOneHalf · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters::classic::{Classic, Interleaved};

airwindows_dsp::plugin!(stereo, Classic<Interleaved,true>, metadata::METADATA);
