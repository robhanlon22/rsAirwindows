use airwindows_dsp::Metadata;

pub(super) const METADATA: Metadata = Metadata::stereo("Console8ChannelHype", &[])
    .with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 47);
