//! PunchyGuitar · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{console::purest, guitar};

airwindows_dsp::plugin!(stereo, guitar::Gated<State, true>, metadata::METADATA);

#[derive(Default)]
struct State {
    stages: [[purest::Compensation; 16]; 2],
}

impl guitar::GatedShaper for State {
    fn retire(&mut self, stage: usize) {
        for channel in &mut self.stages {
            channel[stage] = Default::default();
        }
    }

    fn process(&mut self, stage: usize, drive: f64, mut frame: [f64; 2]) -> [f64; 2] {
        for (ch, x) in frame.iter_mut().enumerate() {
            let driven = *x * drive;
            *x = self.stages[ch][stage].apply(driven, purest::channel(driven));
        }
        frame
    }
}
