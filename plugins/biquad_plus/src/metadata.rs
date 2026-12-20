use airwindows_dsp::{Metadata, Parameter, biquad};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BiquadPlus",
    &[
        Parameter::new("Filter Type", 1.0).menu(biquad::FILTER_TYPES),
        Parameter::new("Target Frequency", 0.5)
            .short("Target Freq")
            .curve(|x| (20_000.0 * x * x * x).max(4.41))
            .unit("Hz"),
        Parameter::new("Q", 0.5).curve(biquad::resonance),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
