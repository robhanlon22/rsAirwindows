use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "CStrip",
    "rscstr",
    &[
        Parameter::new("Treble", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Mid", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Bass", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Lowpass", 1.0)
            .curve(|x| x * x * 15.0 + 1.0)
            .unit("kHz"),
        Parameter::new("TrebFrq", 0.4)
            .curve(|x| x * x * 15.0 + 1.0)
            .unit("kHz"),
        Parameter::new("BassFrq", 0.4)
            .curve(|x| x * x * 1570.0 + 30.0)
            .unit("Hz"),
        Parameter::new("Hipass", 0.0)
            .curve(|x| x * x * 1570.0 + 30.0)
            .unit("Hz"),
        Parameter::new("Gate", 0.0),
        Parameter::new("Compres", 0.0),
        Parameter::new("CompSpd", 0.0),
        Parameter::new("TimeLag", 0.0),
        Parameter::new("OutGain", 0.5)
            .linear(-18.0, 18.0)
            .unit("dB"),
    ],
);
