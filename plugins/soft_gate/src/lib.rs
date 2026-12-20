//! SoftGate · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::linked::{Stereo, soft_gate::SoftGate};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<Stereo<SoftGate>, 3, 0b001>,
    metadata::METADATA
);
