use airwindows_dsp::{Metadata, Parameter};

pub(super) const ALGORITHM: airwindows_dsp::Menu = airwindows_dsp::Menu::with_selector(
    &[
        "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17",
    ],
    |x, _| (x * 16.9) as usize,
);

pub(super) const METADATA: Metadata = Metadata::stereo(
    "VoiceOfTheStarship",
    &[
        Parameter::percent("Filter", 0.5),
        Parameter::new("Algorithm", 0.0).menu(ALGORITHM),
    ],
);
