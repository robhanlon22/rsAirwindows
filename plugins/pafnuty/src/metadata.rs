use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Pafnuty",
    &[
        Parameter::new("2nd Harmonic", 0.5).linear(-1.0, 1.0),
        Parameter::new("3rd Harmonic", 0.5).linear(-1.0, 1.0),
        Parameter::new("4th Harmonic", 0.5).linear(-1.0, 1.0),
        Parameter::new("5th Harmonic", 0.5).linear(-1.0, 1.0),
        Parameter::new("6th Harmonic", 0.5).linear(-1.0, 1.0),
        Parameter::new("7th Harmonic", 0.5).linear(-1.0, 1.0),
        Parameter::new("8th Harmonic", 0.5).linear(-1.0, 1.0),
        Parameter::new("9th Harmonic", 0.5).linear(-1.0, 1.0),
        Parameter::new("10th Harmonic", 0.5).linear(-1.0, 1.0),
        Parameter::new("11th Harmonic", 0.5).linear(-1.0, 1.0),
        Parameter::new("12th Harmonic", 0.5).linear(-1.0, 1.0),
        Parameter::new("13th Harmonic", 0.5).linear(-1.0, 1.0),
        Parameter::new("Harmonic Mix", 1.0).bipolar_percent(),
    ],
);
