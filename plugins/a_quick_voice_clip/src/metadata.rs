use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "AQuickVoiceClip",
    &[Parameter::new("Highpass", 0.42)
        .curve(|x| x.powi(3) * 2070.0 + 30.0)
        .unit("Hz")],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
