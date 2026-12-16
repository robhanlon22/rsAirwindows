use airwindows_dsp::Metadata;

pub(super) const METADATA: Metadata = Metadata::stereo(
    "kCathedral5",
    "rskct5",
    &airwindows_dsp::reverb::positioned(0.24, 0.5),
);
