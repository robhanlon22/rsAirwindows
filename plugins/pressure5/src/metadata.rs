use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Pressure5",
    &[
        Parameter::percent("Pressure", 0.0),
        Parameter::percent("Speed", 0.25),
        Parameter::percent("Gain Curve", 1.0),
        Parameter::new("Slew Sensitivity", 0.5).bipolar_percent(),
        Parameter::new("Output", 0.5).gain_db(4.0, 2.0),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::aligned_latency::<44100>, 1);
