use airwindows_dsp::{Metadata, Parameter, biquad};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Biquad2",
    &[
        Parameter::new("Filter Type", 1.0).menu(biquad::FILTER_TYPES),
        Parameter::new("Frequency", 0.5)
            .curve(|x| (x * x * 0.39).max(0.0015) * 44_100.0)
            .unit("Hz"),
        Parameter::new("Q", 0.5).curve(|x| (x * x * 49.99 + 0.01).max(1.0)),
        Parameter::new("Output", 1.0).decibels(),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
