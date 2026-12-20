use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "YNotBandpass",
    &[
        Parameter::new("Gain", 0.1).gain_db(10.0, 1.0),
        Parameter::new("Frequency", 0.5)
            .curve(|x| (x.powf(3.0) * 20_000.0).max(15.0))
            .unit("Hz"),
        Parameter::percent("Resonance", 0.1),
        Parameter::percent("Resonance Edge", 0.1),
        Parameter::new("Output", 1.0).decibels(),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
