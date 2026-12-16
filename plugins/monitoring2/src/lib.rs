//! Monitoring2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{monitor::Monitor, quantize::Dark32};

airwindows_dsp::plugin!(stereo, Monitor<Dark32>, metadata::METADATA);
