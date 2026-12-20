use airwindows_dsp::Metadata;

pub(super) const METADATA: Metadata = Metadata::stereo("DitherMeDiskers", &[])
    .with_rate_dependent_latency(airwindows_dsp::raw_quantizer::latency, 1);
