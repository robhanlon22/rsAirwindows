//! VerbSixes · Airwindows (MIT)
use crate::reverb::render::Interpolator;
use crate::reverb::{delay_banks, reset_banks, Banks, Clock, Tail};
use crate::{Descriptor, Kernel};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("VerbSixes", "rsvsix", &[]);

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

fn diffuse([a, b, c, d]: [f64; 4]) -> [f64; 4] {
    [
        a - (b + c + d),
        b - (a + c + d),
        c - (a + b + d),
        d - (a + b + c),
    ]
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
        precision: crate::Precision,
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
                    let mut values = previous[channel].map(|f| input[channel] + f * (FOUR * 0.345));
                    for (index, taps) in stages.iter_mut().enumerate() {
                        if index != 0 {
                            values = diffuse(values);
                        }
                        for (value, delay) in values.iter_mut().zip(taps) {
                            *value = delay.process(*value);
                        }
                    }
                    let [a, b, c, d] = values;
                    early[channel] = (a + b + c + d) * (FOUR * 0.22);
                    let other = 1 - channel;
                    let mut feedback = diffuse(values);
                    let first = feedback[0];
                    feedback[0] = (first + first + first + previous[other][0].abs()) * 0.25;
                    self.feedback[other] = feedback;
                }
                self.late.process(early, SIX * 0.277, SIX * 0.29, true)
            },
        );
    }
}
