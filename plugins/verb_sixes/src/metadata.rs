use airwindows_dsp::Metadata;

pub(super) const METADATA: Metadata = Metadata::stereo("VerbSixes", &[])
    .with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
