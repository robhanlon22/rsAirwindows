use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "IronOxide5",
    &[
        Parameter::new("Input Trim", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
        Parameter::new("High Tape Speed", 0.562_341_33)
            .short("High Speed")
            .curve(|x| x * x * x * x * 148.5 + 1.5)
            .unit("ips"),
        Parameter::new("Low Tape Speed", 0.562_341_33)
            .curve(|x| x * x * x * x * 148.5 + 1.5)
            .unit("ips"),
        Parameter::percent("Flutter", 0.5),
        Parameter::percent("Noise", 0.5),
        Parameter::new("Output Trim", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<44100>, 0);
