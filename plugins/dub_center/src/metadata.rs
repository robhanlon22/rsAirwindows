use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DubCenter",
    &[
        Parameter::percent("Treble Grind", 0.9),
        Parameter::new("Grind Output", 0.5).linear(-1.0, 1.0),
        Parameter::percent("Crossover", 0.74),
        Parameter::percent("Bass Drive", 1.0),
        Parameter::percent("Bass Voicing", 0.95),
        Parameter::new("Bass Output", 0.5).linear(-1.0, 1.0),
        Parameter::percent("Sub Drive", 0.2),
        Parameter::percent("Sub Voicing", 0.2),
        Parameter::new("Sub Output", 0.5).linear(-1.0, 1.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
