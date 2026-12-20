//! kGuitarHall2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    reverb::{
        Clock, FirstTap, PositionedEarly, Tail,
        render::{Interpolator, PearChain, regeneration},
    },
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<State, 6, airwindows_dsp::resample::Linear<5>>;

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
    early: PositionedEarly,
    tail: Tail,
    filters: PearChain<3>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            interpolator: Interpolator::default(),
            early: PositionedEarly::new(LATE),
            tail: Tail::new(LATE),
            filters: Default::default(),
        }
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.interpolator = Interpolator::default();
        self.early.reset();
        self.tail.reset();
        self.filters = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        const SENSITIVITY: [f64; 3] = [0.125, 1.0, 1.0];
        let &[regen, rate, filter, early, position, _] = params;
        let regen = regeneration(regen);
        let rate = Clock::room(rate);
        let frequency = f64::from(filter) + 0.02;
        let early_level = f64::from(early);
        self.early.set_position(position);
        self.interpolator
            .render(&rate, -0.0625, precision, [left, right], |input| {
                let early = self.early.process(input);
                let filtered = self.filters.process(early, frequency, SENSITIVITY);
                let tail = self
                    .tail
                    .process(filtered, regen, 0.001953125, FirstTap::Rectified);
                std::array::from_fn(|ch| tail[ch] + early[ch] * early_level)
            });
    }
}
