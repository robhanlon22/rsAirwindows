use airwindows_dsp::{Metadata, Parameter, console::mackity::INPUT_TRIM};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Mackity",
    &[INPUT_TRIM, Parameter::new("Output Pad", 1.0).decibels()],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
