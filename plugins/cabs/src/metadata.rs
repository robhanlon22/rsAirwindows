use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "High Power Stack",
    "Vintage Stack",
    "Boutique Stack",
    "Large Combo",
    "Small Combo",
    "Bass Amp",
]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Cabs",
    &[
        Parameter::new("Cabinet Type", 0.0).menu(MODES),
        Parameter::percent("Intensity", 0.66),
        Parameter::percent("Room Loudness", 0.33),
        Parameter::percent("Cabinet Size", 0.66),
        Parameter::percent("Off Axis", 0.33),
        Parameter::new("Output", 0.5).gain_db(1.0, 2.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::full_window_latency, 0);
