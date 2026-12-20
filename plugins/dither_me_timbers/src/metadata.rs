use airwindows_dsp::Metadata;

pub(super) const METADATA: Metadata = Metadata::stereo("DitherMeTimbers", &[])
    .with_rate_dependent_latency(airwindows_dsp::raw_quantizer::latency, 1);
