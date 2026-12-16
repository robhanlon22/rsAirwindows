//! StarChild · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::grain::Reflections;

airwindows_dsp::plugin!(stereo, Reflections<false>, metadata::METADATA);
