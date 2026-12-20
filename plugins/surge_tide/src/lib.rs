//! SurgeTide · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, surge::Tide};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Stereo<Tide>, 3>,
    metadata::METADATA
);
