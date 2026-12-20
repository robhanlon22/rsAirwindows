use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Parametric",
    &[
        Parameter::new("Treble Frequency", 0.5)
            .short("Treble Freq")
            .curve(|x| x.powf(3.0) * 14_500.0 + 1_500.0)
            .unit("Hz"),
        Parameter::percent("Treble", 0.5),
        Parameter::percent("Treble Resonance", 0.5).short("Treble Res"),
        Parameter::new("High Mid Frequency", 0.5)
            .short("High Mid Freq")
            .curve(|x| x.powf(3.0) * 6_400.0 + 600.0)
            .unit("Hz"),
        Parameter::percent("High Mid", 0.5),
        Parameter::percent("High Mid Resonance", 0.5).short("High Mid Res"),
        Parameter::new("Low Mid Frequency", 0.5)
            .short("Low Mid Freq")
            .curve(|x| x.powf(3.0) * 2_200.0 + 20.0)
            .unit("Hz"),
        Parameter::percent("Low Mid", 0.5),
        Parameter::percent("Low Mid Resonance", 0.5).short("Low Mid Res"),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 48);
