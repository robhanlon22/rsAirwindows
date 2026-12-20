use airwindows_dsp::{Metadata, reverb};

pub(super) const METADATA: Metadata =
    Metadata::stereo("kGuitarHall2", &reverb::positioned(0.5, 0.5))
        .with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
