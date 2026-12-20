use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "Dark", "Rock", "Lush", "Vibe", "Holo", "Punch", "Steel", "Tube",
]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "BussColors4",
    &[
        Parameter::new("Console Type", 0.0).menu(MODES),
        Parameter::new("Input Trim", 0.5)
            .linear(-180.0 / 7.0, 180.0 / 7.0)
            .with_clap_range(-18.0, 18.0)
            .unit("dB"),
        Parameter::new("Output Trim", 0.5)
            .linear(-180.0 / 7.0, 180.0 / 7.0)
            .with_clap_range(-18.0, 18.0)
            .unit("dB"),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
