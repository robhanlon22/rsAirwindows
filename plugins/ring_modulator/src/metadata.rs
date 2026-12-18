use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "RingModulator",
    &[
        Parameter::new("Left Frequency", 0.5)
            .short("Left Freq")
            .curve(airwindows_dsp::ring::frequency_hz)
            .unit("Hz"),
        Parameter::new("Right Frequency", 0.5)
            .short("Right Freq")
            .curve(airwindows_dsp::ring::frequency_hz)
            .unit("Hz"),
        Parameter::percent("Soar", 0.0),
        Parameter::percent("Dry/Wet", 0.0),
    ],
);
