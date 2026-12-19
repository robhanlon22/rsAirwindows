use airwindows_dsp::Metadata;

pub(super) const METADATA: Metadata = Metadata::stereo("LeftoMono", &[]).with_tail(|_| 0);
