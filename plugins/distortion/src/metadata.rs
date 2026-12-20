use airwindows_dsp::{Metadata, Parameter, distortion::MODES};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Distortion",
    &[
        Parameter::new("Input Gain", 0.5)
            .curve(|x| (x - 0.5) * 24.0)
            .unit("dB"),
        Parameter::new("Mode", 0.5).menu(MODES),
        Parameter::new("Output Gain", 0.5)
            .curve(|x| (x - 0.5) * 24.0)
            .unit("dB"),
        Parameter::percent("Dry/Wet", 1.0),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 48);
