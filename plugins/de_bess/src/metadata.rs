use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const MODES: Menu = Menu::with_selector(&["Processed", "Removed Signal"], |x, _| {
    usize::from(x > 0.49999)
});

pub(super) const METADATA: Metadata = Metadata::stereo(
    "DeBess",
    &[
        Parameter::percent("Intensity", 0.0),
        Parameter::percent("Sharpness", 0.5),
        Parameter::percent("Depth", 0.5),
        Parameter::percent("Filter", 0.5),
        Parameter::new("Monitor", 0.0).menu(MODES),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
