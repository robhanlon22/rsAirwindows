use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "ToTape7Mono",
    &[
        Parameter::percent("Encode Amount", 0.5),
        Parameter::percent("Encode Frequency", 0.5).short("Encode Freq"),
        Parameter::new("Tape Drive", 0.5).gain_db(4.0, 2.0),
        Parameter::percent("Flutter", 0.5),
        Parameter::percent("Flutter Speed", 0.5),
        Parameter::percent("Bias", 0.5),
        Parameter::percent("Head Bump", 0.5),
        Parameter::new("Head Bump Frequency", 0.142_857_15)
            .short("Bump Freq")
            .linear(25.0, 200.0)
            .unit("Hz"),
        Parameter::percent("Decode Amount", 0.5),
        Parameter::percent("Decode Frequency", 0.5).short("Decode Freq"),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::aligned_latency::<44100>, 1);
