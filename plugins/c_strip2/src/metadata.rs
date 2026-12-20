use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "CStrip2",
    &[
        Parameter::new("Treble", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Mid", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Bass", 0.5).linear(-12.0, 12.0).unit("dB"),
        Parameter::new("Treble Frequency", 0.5)
            .short("Treble Freq")
            .curve(|x| x * x * 15.0 + 1.0)
            .unit("kHz"),
        Parameter::new("Bass Frequency", 0.5)
            .curve(|x| x * x * 1570.0 + 30.0)
            .unit("Hz"),
        Parameter::percent("Lowpass", 1.0),
        Parameter::percent("Highpass", 0.0),
        Parameter::percent("Compression", 0.0),
        Parameter::percent("Compressor Speed", 0.0).short("Comp Speed"),
        Parameter::percent("Output", 0.33),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
