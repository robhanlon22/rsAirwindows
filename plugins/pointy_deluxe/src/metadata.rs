use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PointyDeluxe",
    &[
        Parameter::percent("Band 1 (Hell)", 0.5),
        Parameter::percent("Band 2 (Fizz)", 0.5),
        Parameter::percent("Band 3 (Pick)", 0.5),
        Parameter::percent("Band 4 (Satan)", 0.5),
        Parameter::percent("Band 5 (Danger)", 0.5),
        Parameter::percent("Band 6 (Critical)", 0.5).short("6 (Critical)"),
        Parameter::percent("Band 7 (High Meat)", 0.5).short("7 (High Meat)"),
        Parameter::percent("Band 8 (Low Meat)", 0.5).short("8 (Low Meat)"),
        Parameter::percent("Band 9 (Swing)", 0.5),
        Parameter::percent("Band 10 (Rarely)", 0.5),
    ],
)
.with_rate_dependent_latency(
    airwindows_dsp::resample::latency_with_lookahead::<44100, 1>,
    1,
);
