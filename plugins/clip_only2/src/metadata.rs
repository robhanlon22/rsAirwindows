use airwindows_dsp::Metadata;

pub(super) const METADATA: Metadata = Metadata::stereo("ClipOnly2", &[])
    .with_rate_dependent_latency(airwindows_dsp::clip::TimedClipOnly2::latency, 1);
