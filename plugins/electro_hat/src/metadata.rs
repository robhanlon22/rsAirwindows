use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "Synth Hat",
    "Electro Hat",
    "Dense Hat",
    "606 Style",
    "808 Style",
    "909 Style",
]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ElectroHat",
    &[
        Parameter::new("Hi-Hat Type", 0.0).menu(MODES),
        Parameter::percent("Trim", 0.5),
        Parameter::percent("Brightness", 1.0),
        Parameter::percent("Output", 0.1),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
