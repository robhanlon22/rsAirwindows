use airwindows_dsp::Metadata;

pub(super) const METADATA: Metadata = Metadata::stereo("GuitarConditioner", &[])
    .with_rate_dependent_latency(airwindows_dsp::oversampling::midpoint_latency, 24);
