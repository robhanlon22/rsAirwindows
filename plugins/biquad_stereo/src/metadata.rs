use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::indexed(&["Lowpass", "Highpass", "Bandpass", "Notch"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BiquadStereo",
    &[
        Parameter::new("Filter Type", 0.0).menu(MODES),
        Parameter::new("Relative Frequency", 0.499_950_02)
            .short("Relative Freq")
            .curve(|x| ((x * 0.9999 + 0.0001) * 0.499).max(0.0001) * 200.0)
            .unit("% of Nyquist"),
        Parameter::new("Q", 0.023_244_414).linear(0.01, 30.0),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
);
