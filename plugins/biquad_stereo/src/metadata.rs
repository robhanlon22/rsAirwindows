use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::indexed(&["Lowpass", "Highpass", "Bandpass", "Notch"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BiquadStereo",
    &[
        Parameter::new("Filter Type", 0.0).menu(MODES),
        Parameter::new("Frequency", 0.499_950_02)
            .curve(|x| airwindows_dsp::biquad::classic_percent(x * 0.9999 + 0.0001))
            .unit("% Nyquist"),
        Parameter::new("Q", 0.023_244_414).linear(0.01, 30.0),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
);
