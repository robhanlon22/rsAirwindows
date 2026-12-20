use airwindows_dsp::{Metadata, reverb::render::PREDELAY_CONTROLS};

pub(super) const METADATA: Metadata = Metadata::stereo("kCathedral4", PREDELAY_CONTROLS)
    .with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
