use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Pear2",
    &[
        Parameter::percent("Frequency", 1.0),
        Parameter::percent("Nonlinearity", 0.5),
        Parameter::new("Stages", 0.5)
            .curve(|x| (x.powf(3.0) * 16.0).ceil())
            .unit("stages"),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
