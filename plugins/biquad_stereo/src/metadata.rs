use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::indexed(&["Lowpass", "Highpass", "Bandpass", "Notch"]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BiquadStereo",
    "rsbiqs",
    &[
        Parameter::new("Type", 0.0).menu(MODES),
        Parameter::new("Freq", 0.499_950_02).linear(0.0001, 1.0),
        Parameter::new("Q", 0.023_244_414).linear(0.01, 30.0),
        Parameter::new("Inv/Dry/Wet", 1.0).linear(-1.0, 1.0),
    ],
);
