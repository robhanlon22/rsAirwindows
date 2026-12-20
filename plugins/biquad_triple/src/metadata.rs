use airwindows_dsp::{Metadata, Parameter, biquad};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BiquadTriple",
    &[
        Parameter::new("Filter Type", 1.0).menu(biquad::FILTER_TYPES),
        Parameter::new("Frequency", 0.5)
            .curve(biquad::cubic_hz)
            .unit("Hz"),
        Parameter::new("Q", 0.5).curve(biquad::resonance),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
