use airwindows_dsp::Metadata;

pub(super) const METADATA: Metadata = Metadata::stereo(
    "kAlienSpaceship",
    &airwindows_dsp::reverb::positioned(0.5, 0.5),
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
