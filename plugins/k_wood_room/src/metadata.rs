use airwindows_dsp::{Metadata, reverb};

pub(super) const METADATA: Metadata =
    Metadata::stereo("kWoodRoom", &reverb::positioned(0.25, 0.75))
        .with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
