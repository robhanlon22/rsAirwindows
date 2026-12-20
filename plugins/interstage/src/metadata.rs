use airwindows_dsp::Metadata;

pub(super) const METADATA: Metadata = Metadata::stereo("Interstage", &[])
    .with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
