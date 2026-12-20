use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::indexed(&[
    "Dark",
    "Ten Nines",
    "TPDF",
    "Paul Dither",
    "Not Just Another Dither",
    "Bypass",
]);

pub(super) const METADATA: Metadata = Metadata::mono(
    "MasteringMono",
    &[
        Parameter::percent("Glue", 0.0),
        Parameter::percent("Scope", 0.5),
        Parameter::percent("Skronk", 0.5),
        Parameter::percent("Girth", 0.5),
        Parameter::percent("Drive", 0.5),
        Parameter::new("Dither", 1.0).menu(MODES),
    ],
)
.with_rate_dependent_latency(
    airwindows_dsp::resample::latency_with_lookahead::<44100, 1>,
    1,
);
