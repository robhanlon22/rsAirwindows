//! StarChild2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::grain::Reflections;

airwindows_dsp::plugin!(stereo, Reflections<true>, metadata::METADATA);
