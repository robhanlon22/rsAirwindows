//! Early reflections, drifting feedback and variable-rate output used by
//! kCyberCity and the kRockstar series.
use super::{
    matrix::{EarlyMatrix, LateMatrix, Topology},
    render::Accumulator,
};
use crate::noise;
use std::array;

type Frame = [f64; 2];
pub(crate) type Lengths = [[usize; 6]; 6];

pub(crate) const ROCKSTAR_DELAYS: Lengths = [
    [17, 204, 173, 29, 151, 372],
    [1090, 132, 71, 215, 1558, 61],
    [32, 71, 938, 1695, 129, 11],
    [131, 1682, 103, 107, 109, 113],
    [800, 60, 40, 157, 149, 1580],
    [157, 1645, 28, 6, 179, 600],
];

pub(crate) trait Venue: Send {
    const LENGTHS: Lengths;
    const COLOR_PERIOD: u8;
    const COLOR_STEP: f64;
    const FEEDBACK_PERIOD: u8;
    const FEEDBACK_STEP: f64;
    const MAX_FEEDBACK: f64;
    const VOLUME: f64;

    fn boost(quiet: f64) -> f64;
    fn topology(noise: f64) -> Topology;
}

pub(crate) struct Rate {
    pub step: f64,
    pub limit: f64,
    trim: f64,
}

impl Rate {
    pub(crate) fn rockstar(control: f32, scale: f64) -> Self {
        let requested = f64::from(control) * (scale / (scale + 0.99999)) / scale;
        let period = (1.0 / requested.max(0.0005).min(1.0 / scale)).floor();
        let step = 0.99999999 / period;
        Self {
            step,
            limit: 1.0 - step * (period / (period + 1.0)),
            trim: 1.0,
        }
    }

    pub(crate) fn city(scale: f64) -> Self {
        let period = (1.0 / (1.0 / scale).clamp(0.0005, 1.0)).floor();
        let step = 1.0 / period;
        Self {
            step,
            limit: 1.0,
            trim: 1.0 - step * (period / (period + 1.0)),
        }
    }
}

#[derive(Default)]
struct Drift {
    value: f64,
    timer: u8,
}

impl Drift {
    fn advance(&mut self, seed: u32, period: u8, amount: f64, target: f64) -> f64 {
        let change = (f64::from(seed) / noise::UINT_MAX - 0.5) * amount;
        self.timer += 1;
        if self.timer > period {
            self.timer = 0;
            self.value += if self.value > target {
                -change.abs()
            } else {
                change.abs()
            };
        } else {
            self.value += change;
        }
        self.value
    }
}

pub(crate) struct Stage<V> {
    early: EarlyMatrix,
    late: LateMatrix,
    rate: Accumulator,
    color: Drift,
    feedback: Drift,
    venue: std::marker::PhantomData<V>,
}

pub(crate) struct Tuning {
    target: [[usize; 3]; 3],
    regen: f64,

    rate: Rate,
}

impl<V: Venue> Stage<V> {
    pub(crate) fn new(mut old: Option<&mut Self>) -> Self {
        Self {
            early: EarlyMatrix::initialize(V::LENGTHS, old.as_deref_mut().map(|s| &mut s.early)),
            late: LateMatrix::initialize(V::LENGTHS, old.map(|s| &mut s.late)),
            rate: Default::default(),
            color: Default::default(),
            feedback: Drift {
                value: 0.0006,
                timer: 0,
            },
            venue: std::marker::PhantomData,
        }
    }

    pub(crate) fn tune(&self, position: f32, regen: f32, rate: Rate) -> Tuning {
        Tuning {
            target: self.early.lengths_for(position),
            regen: (1.0 - (1.0 - f64::from(regen)).powf(3.0)) * V::MAX_FEEDBACK,
            rate,
        }
    }

    fn tail(
        &mut self,
        input: Frame,
        early: Frame,
        tuning: &Tuning,
        seeds: &noise::Stereo,
    ) -> Frame {
        let quiet = 1.0 - input[0].abs().max(input[1].abs()).min(1.0);

        let target = (tuning.regen + V::boost(quiet)).min(V::MAX_FEEDBACK);
        let color = self
            .color
            .advance(seeds.left, V::COLOR_PERIOD, V::COLOR_STEP, 0.0);
        let feedback =
            self.feedback
                .advance(seeds.right, V::FEEDBACK_PERIOD, V::FEEDBACK_STEP, target);
        let residual = array::from_fn(|ch| input[ch] - early[ch]);
        self.late
            .process(residual, feedback, V::VOLUME, V::topology(color))
    }

    pub(crate) fn process(
        &mut self,
        dry: Frame,
        tuning: &Tuning,
        seeds: &noise::Stereo,
        filter: impl FnOnce(Frame) -> Frame,
    ) -> Frame {
        let rate = &tuning.rate;
        if let Some(input) = self.rate.accumulate(dry, rate.step, rate.limit, false) {
            self.early.retune_if_quiet(&tuning.target, dry);
            let early = self.early.process(input);
            let late = filter(self.tail(input, early, tuning, seeds));
            self.rate.push(array::from_fn(|ch| late[ch] + early[ch]));
        }
        self.rate.quadratic(rate.trim, -0.0625)
    }
}

/// The upstream averaging cursor stays on slot zero. Every other slot
/// remains silent, so each stage only divides the current frame by its length.
#[derive(Default)]
pub(crate) struct Darken(Frame);
impl Darken {
    pub(crate) fn process(&mut self, input: Frame, scale: f64, sensitivity: f64) -> Frame {
        let length = (scale * 2.0).floor().clamp(2.0, 32.0);
        let mut dark = input;
        for divisor in [32.0, 16.0, 8.0, 4.0, 2.0] {
            if length >= divisor {
                dark = dark.map(|x| (0.0 + x) / divisor);
            }
        }
        let frame = array::from_fn(|ch| {
            let slew = ((self.0[ch] - input[ch]).abs() * sensitivity * scale).min(1.0);
            let mix = 1.0 - (1.0 - slew - slew);
            input[ch] * (1.0 - mix) + dark[ch] * mix
        });
        self.0 = dark;
        frame
    }
}
