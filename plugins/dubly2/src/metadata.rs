use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Dubly2",
    &[
        Parameter::percent("Encode Amount", 0.5),
        Parameter::percent("Encode Frequency", 0.5).short("Encode Freq"),
        Parameter::percent("Tape Drive", 0.0),
        Parameter::percent("Decode Amount", 0.5),
        Parameter::percent("Decode Frequency", 0.5).short("Decode Freq"),
        Parameter::percent("Output Pad", 0.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
