use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "TexturizeMS",
    &[
        Parameter::percent("Mid Brightness", 0.5),
        Parameter::percent("Mid Punch", 0.5),
        Parameter::percent("Mid Dry/Wet", 0.5),
        Parameter::percent("Side Brightness", 0.5).short("Side Bright"),
        Parameter::percent("Side Punch", 0.5),
        Parameter::percent("Side Dry/Wet", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
