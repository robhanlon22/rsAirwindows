use airwindows_dsp::{Metadata, Parameter, biquad};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BiquadOneHalf",
    &[
        Parameter::new("Filter Type", 0.0).menu(biquad::FILTER_TYPES),
        Parameter::new("Frequency", 0.0)
            .curve(|x| biquad::cubic_hz(x) * 0.5)
            .unit("Hz"),
        Parameter::new("Q", 0.0).curve(biquad::resonance),
        Parameter::new("Invert/Dry/Wet", 0.0).bipolar_percent(),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
