use airwindows_dsp::{Menu, Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "LRConvolve3",
    &[
        Parameter::percent("Smooth", 0.0),
        Parameter::new("Carrier Channel", 0.0)
            .short("Carrier")
            .menu(Menu::with_selector(&["Left", "Right"], |x, _| {
                usize::from(x > 0.5)
            })),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
