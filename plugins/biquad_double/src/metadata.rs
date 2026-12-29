use airwindows_dsp::{Metadata, Parameter, biquad};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BiquadDouble",
    &[
        Parameter::new("Filter Type", 1.0).menu(biquad::FILTER_TYPES),
        Parameter::new("Frequency", 0.5)
            .curve(biquad::cubic_percent)
            .unit("% Nyquist"),
        Parameter::new("Q", 0.5).curve(biquad::resonance),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
);
