use airwindows_dsp::{Metadata, Parameter, biquad};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BiquadOneHalf",
    &[
        Parameter::new("Filter Type", 0.0).menu(biquad::FILTER_TYPES),
        Parameter::new("Relative Frequency", 0.0)
            .short("Relative Freq")
            .curve(biquad::percent_nyquist)
            .unit("% of Nyquist"),
        Parameter::new("Q", 0.0).curve(biquad::resonance),
        Parameter::new("Invert/Dry/Wet", 0.0).bipolar_percent(),
    ],
);
