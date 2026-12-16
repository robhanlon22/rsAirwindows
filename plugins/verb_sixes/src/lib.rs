//! VerbSixes · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    reverb::{
        Banks, Clock, FirstTap, Tail, delay_banks,
        four::{diffuse, reflections},
        render::Interpolator,
        reset_banks,
    },
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

const LATE: [[usize; 6]; 6] = [
    [729, 1170, 20, 1089, 17, 221],
    [180, 332, 119, 657, 1129, 1142],
    [742, 30, 786, 124, 1107, 85],
    [1164, 1052, 416, 642, 427, 120],
    [891, 22, 1171, 278, 476, 376],
    [573, 1089, 487, 123, 329, 465],
];
const EARLY: [[usize; 4]; 4] = [
    [1060, 3620, 1750, 530],
    [2930, 4460, 6820, 1090],
    [6770, 6120, 6110, 5400],
    [6930, 3650, 2330, 6660],
];

struct State {
    early: Banks<4>,
    feedback: [[f64; 4]; 2],
    late: Tail,
    clock: Interpolator,
}

impl Default for State {
    fn default() -> Self {
        Self {
            early: delay_banks(EARLY),
            feedback: [[0.0; 4]; 2],
            late: Tail::new(LATE),
            clock: Interpolator::default(),
        }
    }
}

impl Kernel<0> for State {
    fn reset(&mut self) {
        reset_banks(&mut self.early);
        self.feedback = [[0.0; 4]; 2];
        self.late.reset();
        self.clock = Interpolator::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        const FOUR: f64 = 0.0625 + 0.0625 + 0.03125;
        const SIX: f64 = 0.0009765625 + 0.0009765625 + 0.001953125;
        self.clock.render(
            &Clock::fixed(1.0, rate),
            0.125,
            1.0,
            precision,
            [left, right],
            |input| {
                let previous = self.feedback;
                let mut early = [0.0; 2];
                for (channel, stages) in self.early.iter_mut().enumerate() {
                    let values = reflections(
                        stages,
                        input[channel],
                        previous[channel],
                        FOUR * 0.345,
                        diffuse,
                    );
                    let [a, b, c, d] = values;
                    early[channel] = (a + b + c + d) * (FOUR * 0.22);
                    let other = 1 - channel;
                    let mut feedback = diffuse(values);
                    let first = feedback[0];
                    feedback[0] = (first + first + first + previous[other][0].abs()) * 0.25;
                    self.feedback[other] = feedback;
                }
                self.late
                    .process(early, SIX * 0.277, SIX * 0.29, FirstTap::Rectified)
            },
        );
    }
}
