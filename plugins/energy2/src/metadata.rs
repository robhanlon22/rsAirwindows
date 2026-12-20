use airwindows_dsp::{Metadata, Parameter};

pub(super) const METADATA: Metadata = Metadata::stereo(
    "Energy2",
    &[
        Parameter::new("Hiss (2 samples at 44.1 kHz)", 0.5)
            .short("Hiss")
            .linear(-1.0, 1.0),
        Parameter::new("Glitter (3 samples at 44.1 kHz)", 0.5)
            .short("Glitter")
            .linear(-1.0, 1.0),
        Parameter::new("Rat (4 samples at 44.1 kHz)", 0.5)
            .short("Rat")
            .linear(-1.0, 1.0),
        Parameter::new("Fizz (5 samples at 44.1 kHz)", 0.5)
            .short("Fizz")
            .linear(-1.0, 1.0),
        Parameter::new("Scrape (6 samples at 44.1 kHz)", 0.5)
            .short("Scrape")
            .linear(-1.0, 1.0),
        Parameter::new("Chug (7 samples at 44.1 kHz)", 0.5)
            .short("Chug")
            .linear(-1.0, 1.0),
        Parameter::new("Yowr (8 samples at 44.1 kHz)", 0.5)
            .short("Yowr")
            .linear(-1.0, 1.0),
        Parameter::new("Snarl (9 samples at 44.1 kHz)", 0.5)
            .short("Snarl")
            .linear(-1.0, 1.0),
        Parameter::new("Invert/Dry/Wet", 1.0).bipolar_percent(),
    ],
)
.with_rate_dependent_latency(airwindows_dsp::resample::full_window_latency, 0);
