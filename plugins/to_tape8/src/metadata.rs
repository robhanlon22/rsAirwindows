use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ToTape8",
    &[
        Parameter::new("Input", 0.5).gain_db(4.0, 2.0),
        Parameter::percent("Tilt", 0.5),
        Parameter::percent("Shape", 0.5),
        Parameter::percent("Flutter", 0.5),
        Parameter::percent("Flutter Speed", 0.5),
        Parameter::percent("Bias", 0.5),
        Parameter::percent("Head Bump", 0.5),
        Parameter::new("Head Bump Frequency", 0.5)
            .short("Bump Freq")
            .curve(|x| x * x * 175.0 + 25.0)
            .unit("Hz"),
        Parameter::new("Output", 0.5).gain_db(2.0, 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::aligned_latency::<44100>, 1);
