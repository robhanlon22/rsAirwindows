use airwindows_dsp::{Metadata, Parameter};

pub(super) fn span(time: f64) -> f64 {
    // The original time scale is floor(65535 * 0.499).
    32_701.0 * (time.powf(2.0) * 0.999)
}

pub(super) const METADATA: Metadata = Metadata::stereo(
    "PurestEcho",
    &[
        Parameter::new("Tap 4 Delay", 1.0)
            .curve(|x| span(x) / 44.1)
            .unit("ms"),
        Parameter::percent("Tap 1 Level", 1.0),
        Parameter::percent("Tap 2 Level", 0.0),
        Parameter::percent("Tap 3 Level", 0.0),
        Parameter::percent("Tap 4 Level", 0.0),
    ],
);
