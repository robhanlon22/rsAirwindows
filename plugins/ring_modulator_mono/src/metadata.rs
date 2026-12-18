use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "RingModulatorMono",
    &[
        Parameter::new("Frequency", 0.5)
            .curve(airwindows_dsp::ring::frequency_hz)
            .unit("Hz"),
        Parameter::percent("Soar", 0.0),
        Parameter::percent("Dry/Wet", 0.0),
    ],
);
