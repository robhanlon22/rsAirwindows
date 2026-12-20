use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::new(&[
    "16 kHz", "32 kHz", "44.1 kHz", "48 kHz", "64 kHz", "88.2 kHz", "96 kHz",
]);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "NonlinearSpace",
    &[
        Parameter::new("Internal Rate", 0.3).menu(MODES),
        Parameter::percent("Liveness", 0.5),
        Parameter::percent("Treble", 0.5),
        Parameter::percent("Bass", 0.5),
        Parameter::new("Nonlinearity", 0.5).linear(-1.0, 1.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
