use airwindows_dsp::Metadata;

pub(super) const METADATA: Metadata = Metadata::stereo("VerbSevens", &[])
    .with_rate_dependent_latency(airwindows_dsp::resample::latency::<48000>, 47);
