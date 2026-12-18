use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata =
    Metadata::stereo("PodcastDeluxe", &[Parameter::percent("Boost", 0.5)]);
