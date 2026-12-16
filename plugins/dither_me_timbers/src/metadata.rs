use airwindows_dsp::Metadata;

pub(super) const METADATA: Metadata =
    Metadata::stereo("DitherMeTimbers", "rsdmtb", &[]).with_latency(1);
