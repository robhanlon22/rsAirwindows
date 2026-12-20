use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Ensemble",
    &[
        Parameter::new("Delay Lines", 0.5).curve(|x| (x * 46.0 + 2.9).floor()),
        Parameter::percent("Fullness", 0.0),
        Parameter::percent("Brighten", 1.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
