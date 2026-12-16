use airwindows_dsp::Metadata;

pub(super) const METADATA: Metadata =
    Metadata::stereo("DitherMeDiskers", "rsdmdk", &[]).with_latency(1);
