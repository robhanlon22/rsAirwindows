//! BiquadTriple · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters;

airwindows_dsp::plugin!(
    stereo,
    filters::classic::Classic<filters::classic::Cascade<3>>,
    metadata::METADATA
);
