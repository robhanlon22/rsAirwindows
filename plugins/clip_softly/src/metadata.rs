use airwindows_dsp::Metadata;

pub(super) const METADATA: Metadata = Metadata::stereo("ClipSoftly", &[])
    .with_rate_dependent_latency(airwindows_dsp::clip::lookahead_latency, 1);
