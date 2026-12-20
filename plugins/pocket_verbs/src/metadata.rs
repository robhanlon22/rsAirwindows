use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "Chamber",
    "Spring",
    "Tiled",
    "Room",
    "Stretch",
    "Zarathustra",
]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PocketVerbs",
    &[
        Parameter::new("Type", 0.0).menu(MODES),
        Parameter::percent("Size", 0.5),
        Parameter::percent("Gating", 0.0),
        Parameter::percent("Dry/Wet", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
