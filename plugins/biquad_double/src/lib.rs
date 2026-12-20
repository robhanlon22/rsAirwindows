//! BiquadDouble · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::filters;

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<filters::classic::Cascade<2>, 4, 0b1000>,
    metadata::METADATA
);
