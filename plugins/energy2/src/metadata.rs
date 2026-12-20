use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Energy2",
    &[
        Parameter::new("Hiss (2 Samples)", 0.5).linear(-1.0, 1.0),
        Parameter::new("Glitter (3 Samples)", 0.5)
            .short("Glitter (3 Smp)")
            .linear(-1.0, 1.0),
        Parameter::new("Rat (4 Samples)", 0.5).linear(-1.0, 1.0),
        Parameter::new("Fizz (5 Samples)", 0.5).linear(-1.0, 1.0),
        Parameter::new("Scrape (6 Samples)", 0.5)
            .short("Scrape (6 Smp)")
            .linear(-1.0, 1.0),
        Parameter::new("Chug (7 Samples)", 0.5).linear(-1.0, 1.0),
        Parameter::new("Yowr (8 Samples)", 0.5).linear(-1.0, 1.0),
        Parameter::new("Snarl (9 Samples)", 0.5)
            .short("Snarl (9 Smp)")
            .linear(-1.0, 1.0),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::parallel_latency, 0);
