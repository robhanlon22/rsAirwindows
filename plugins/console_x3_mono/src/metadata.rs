use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::mono(
    "ConsoleX3Mono",
    "rscx3m",
    &[
        Parameter::new("High", 0.5).unit("eq"),
        Parameter::new("HMid", 0.5),
        Parameter::new("LMid", 0.5),
        Parameter::new("Bass", 0.5),
        Parameter::new("HighF", 0.5).unit("freq"),
        Parameter::new("HMidF", 0.5),
        Parameter::new("LMidF", 0.5),
        Parameter::new("BassF", 0.5),
        Parameter::new("Thresh", 1.0).unit("comp"),
        Parameter::new("Attack", 0.382),
        Parameter::new("Release", 0.618),
        Parameter::new("Inv/Wet", 1.0),
        Parameter::new("Input", 0.5).unit("trim"),
        Parameter::new("Cha/Bus", 0.0).unit("mode"),
        Parameter::new("Smooth", 0.5),
        Parameter::new("More", 0.0).unit("tape"),
        Parameter::new("Lowpass", 1.0),
        Parameter::new("LowpasQ", 0.0),
        Parameter::new("Hipass", 0.0),
        Parameter::new("HipassQ", 0.0),
        Parameter::new("Fader", 1.0).unit("fader"),
    ],
);
