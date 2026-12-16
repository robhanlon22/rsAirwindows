//! Monitoring3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{monitor::Monitor, quantize::ShapedDark};

airwindows_dsp::plugin!(stereo, Monitor<ShapedDark>, metadata::METADATA);
