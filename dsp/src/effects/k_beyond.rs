//! kBeyond · Airwindows (MIT)
use crate::reverb::render::{regeneration, Interpolator, Predelay, Reflections};
use crate::reverb::{Clock, Early};
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kBeyond",
    "rskbey",
    &[
        Parameter::new("Regen", 0.5),
        Parameter::new("Derez", 1.0),
        Parameter::new("Filter", 0.5),
        Parameter::new("EarlyRF", 0.5),
        Parameter::new("Predlay", 0.0),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

const LATE: [[usize; 6]; 6] = [
    [2, 3, 536, 190, 504, 609],
    [8, 574, 558, 516, 12, 13],
    [488, 560, 416, 585, 18, 19],
    [495, 21, 30, 578, 104, 487],
    [157, 27, 280, 360, 452, 31],
    [537, 291, 34, 483, 28, 542],
];
const EARLY: [[usize; 3]; 3] = [[250, 1174, 305], [1267, 1240, 1387], [1461, 1448, 1564]];

// Only the previous 47 frames are read by the original 32,768-frame delay.
const HISTORY: usize = 48;
struct State {
    interpolator: Interpolator,
    room: Reflections,
    predelay: Predelay,
    history: [[f64; 2]; HISTORY],
    position: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            interpolator: Interpolator::default(),
            room: Reflections::new(Early::fixed(EARLY, true), LATE),
            predelay: Predelay::default(),
            history: [[0.0; 2]; HISTORY],
            position: 0,
        }
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.interpolator = Interpolator::default();
        self.room.reset();
        self.predelay.reset();
        self.history.fill([0.0; 2]);
        self.position = 0;
    }

    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let regen = regeneration(params[0]);
        let rate = Clock::fixed(params[1], sample_rate);
        let frequency = (f64::from(params[2]) * std::f64::consts::FRAC_PI_2).max(0.5);
        let early_level = f64::from(params[3]);
        let length = Predelay::length(params[4], &rate);
        let wet = f64::from(params[5]);
        let coefficients: [f64; HISTORY - 1] = std::array::from_fn(|i| {
            let x = (i as f64 - 23.0) * frequency;
            if x == 0.0 {
                1.0
            } else {
                x.sin() / x
            }
        });
        let gain = frequency.sqrt();
        self.interpolator
            .render(&rate, 0.125, wet, precision, [left, right], |input| {
                let input = self.predelay.process(input, length);
                self.room
                    .process(input, regen, early_level, false, |early| {
                        self.history[self.position] = early;
                        let mut filtered = [0.0; 2];
                        for (i, weight) in coefficients.iter().enumerate() {
                            let [l, r] = self.history[(self.position + i + 1) % HISTORY];
                            filtered[0] += l * weight;
                            filtered[1] += r * weight;
                        }
                        self.position = (self.position + HISTORY - 1) % HISTORY;
                        filtered.map(|x| x * 0.25 * gain)
                    })
            });
    }
}
