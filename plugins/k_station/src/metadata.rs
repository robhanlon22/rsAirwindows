use airwindows_dsp::Metadata;

pub(super) const METADATA: Metadata = Metadata::stereo(
    "kStation",
    "rsksta",
    &airwindows_dsp::reverb::positioned(0.5, 0.9),
);
