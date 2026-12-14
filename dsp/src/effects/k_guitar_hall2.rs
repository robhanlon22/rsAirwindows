//! kGuitarHall2 · Airwindows (MIT)
use crate::reverb::render::{regeneration, Interpolator, PearChain, Reflections};
use crate::reverb::{Clock, Early};
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kGuitarHall2",
    "rskgti",
    &[
        Parameter::new("Regen", 0.5),
        Parameter::new("Derez", 0.5),
        Parameter::new("Filter", 0.5),
        Parameter::new("EarlyRF", 0.5),
        Parameter::new("Positin", 0.5),
        Parameter::new("Dry/Wet", 0.5),
    ],
);

const LATE: [[usize; 6]; 6] = [
    [1315, 32, 459, 97, 358, 65],
    [47, 67, 1146, 312, 296, 17],
    [35, 1162, 1060, 355, 56, 250],
    [161, 8, 45, 545, 543, 203],
    [590, 24, 121, 35, 52, 874],
    [15, 574, 343, 24, 102, 1168],
];

struct State {
    interpolator: Interpolator,
    room: Reflections,

    filters: PearChain<3>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            interpolator: Interpolator::default(),
            room: Reflections::new(Early::variable(LATE), LATE),

            filters: Default::default(),
        }
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.interpolator = Interpolator::default();
        self.room.reset();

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
        let rate = Clock::new(params[1], Some(crate::math::scale(sample_rate)));
        let frequency = f64::from(params[2]) + 0.02;
        let early_level = f64::from(params[3]);
        self.room.early.set_position(params[4]);
        let wet = f64::from(params[5]);
        self.interpolator
            .render(&rate, -0.0625, wet, precision, [left, right], |input| {
                self.room.process(input, regen, early_level, true, |early| {
                    self.filters.process(early, frequency, [0.125, 1.0, 1.0])
                })
            });
    }
}
