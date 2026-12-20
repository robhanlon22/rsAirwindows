use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "ConsoleHChannel",
    &[
        Parameter::new("Trim", 0.25).menu(airwindows_dsp::console::x2::INPUT_TRIM),
        Parameter::percent("Tape Drive", 0.0),
        Parameter::percent("High", 0.5),
        Parameter::percent("Mid", 0.5),
        Parameter::percent("Low", 0.5),
        Parameter::percent("EQ Blend", 0.0),
        Parameter::new("Treble Frequency", 0.5)
            .short("Treble Freq")
            .curve(|x| x.powf(2.0) * 16_000.0 + 1_000.0)
            .unit("Hz"),
        Parameter::percent("Treble", 0.0),
        Parameter::percent("Treble Crush", 0.5),
        Parameter::new("High Mid Frequency", 0.5)
            .short("High Mid Freq")
            .curve(|x| x.powf(3.0) * 7_000.0 + 300.0)
            .unit("Hz"),
        Parameter::percent("High Mid", 0.0),
        Parameter::percent("High Mid Crush", 0.5),
        Parameter::new("Low Mid Frequency", 0.5)
            .short("Low Mid Freq")
            .curve(|x| x.powf(3.0) * 3_000.0 + 40.0)
            .unit("Hz"),
        Parameter::percent("Low Mid", 0.0),
        Parameter::percent("Low Mid Crush", 0.5),
        Parameter::new("Bass Frequency", 0.5)
            .curve(|x| x.powf(4.0) * 1_000.0 + 20.0)
            .unit("Hz"),
        Parameter::percent("Bass", 0.0),
        Parameter::percent("Bass Crush", 0.5),
        Parameter::percent("Threshold", 1.0),
        Parameter::percent("Attack", 0.5),
        Parameter::percent("Release", 0.5),
        Parameter::percent("Gate", 0.0),
        Parameter::percent("Lowpass", 1.0),
        Parameter::percent("Highpass", 0.0),
        Parameter::new("Pan", 0.5).bipolar_percent(),
        Parameter::percent("Fader", 0.5),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::latency::<96000>, 48);
