//! BiquadDouble · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters;

airwindows_dsp::plugin!(stereo, filters::classic::Cascaded<2>, metadata::METADATA);
