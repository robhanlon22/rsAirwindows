//! kCathedral4 · Airwindows (MIT)
use crate::reverb::render::{regeneration, Interpolator, PearChain, Predelay, Reflections};
use crate::reverb::{Clock, Early};
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kCathedral4",
    "rskctk",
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
    [102, 444, 1196, 273, 655, 99],
    [1419, 952, 10, 314, 545, 1387],
    [2955, 3113, 2534, 2671, 34, 670],
    [341, 237, 63, 2009, 2006, 363],
    [1107, 1500, 1491, 11, 1070, 29],
    [2374, 592, 1671, 270, 1632, 2278],
];
const EARLY: [[usize; 3]; 3] = [[2278, 2955, 3113], [2009, 2374, 2671], [1671, 2006, 2534]];

struct State {
    interpolator: Interpolator,
    room: Reflections,
    predelay: Predelay,
    filters: PearChain<2>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            interpolator: Interpolator::default(),
            room: Reflections::new(Early::fixed(EARLY, false), LATE),
            predelay: Default::default(),
            filters: Default::default(),
        }
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.interpolator = Interpolator::default();
        self.room.reset();
        self.predelay.reset();
        self.filters = Default::default();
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
        let frequency = f64::from(params[2]).powf(3.0) + 0.025;
        let early_level = f64::from(params[3]);
        let length = Predelay::length(params[4], &rate);
        let wet = f64::from(params[5]);
        self.interpolator
            .render(&rate, -0.125, wet, precision, [left, right], |input| {
                let input = self.predelay.process(input, length);
                self.room
                    .process(input, regen, early_level, false, |early| {
                        self.filters.process(early, frequency, [1.0; 2])
                    })
            });
    }
}
