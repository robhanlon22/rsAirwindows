use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "CStrip",
    &[
        Parameter::new("Treble", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Mid", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Bass", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Lowpass", 1.0)
            .curve(|x| x * x * 15.0 + 1.0)
            .unit("kHz"),
        Parameter::new("Treble Frequency", 0.4)
            .short("Treble Freq")
            .curve(|x| x * x * 15.0 + 1.0)
            .unit("kHz"),
        Parameter::new("Bass Frequency", 0.4)
            .curve(|x| x * x * 1570.0 + 30.0)
            .unit("Hz"),
        Parameter::new("Highpass", 0.0)
            .curve(|x| x * x * 1570.0 + 30.0)
            .unit("Hz"),
        Parameter::percent("Gate", 0.0),
        Parameter::percent("Compression", 0.0),
        Parameter::percent("Compressor Speed", 0.0).short("Comp Speed"),
        Parameter::percent("Time Shift", 0.0),
        Parameter::new("Output Gain", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
    ],
);
