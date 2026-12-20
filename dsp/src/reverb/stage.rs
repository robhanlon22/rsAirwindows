//! Early reflections, drifting feedback and variable-rate output used by
//! kCyberCity and the kRockstar series.
use super::{
    PhaseReset, PositionedEarly,
    matrix::{LateMatrix, Topology},
    render::Accumulator,
};
use crate::{Precision, math, noise};
use std::array;

type Frame = [f64; 2];
pub type Lengths = [[usize; 6]; 6];

pub const ROCKSTAR_DELAYS: Lengths = [
    [17, 204, 173, 29, 151, 372],
    [1090, 132, 71, 215, 1558, 61],
    [32, 71, 938, 1695, 129, 11],
    [131, 1682, 103, 107, 109, 113],
    [800, 60, 40, 157, 149, 1580],
    [157, 1645, 28, 6, 179, 600],
];

pub trait Venue: Send {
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

#[derive(Debug)]
pub struct Rate {
    pub step: f64,
    pub limit: f64,
    trim: f64,
    /// Actual updates per second of the reflection and late networks.
    pub updates: f64,
}

impl Rate {
    // At 48 kHz the original kRockstar and VerbSevens controllers
    // divide a unity-rate interval into integer subdivisions.
    pub const ROCKSTAR_HZ: f64 = 48000.;

    pub fn rockstar(control: f32) -> Self {
        let requested = f64::from(control) * (1. / (1. + 0.99999));
        let period = (1. / requested.max(0.0005)).floor();
        let step = 0.99999999 / period;
        Self {
            step,
            updates: Self::ROCKSTAR_HZ / period,
            limit: 1.0 - step * (period / (period + 1.0)),
            trim: 1.0,
        }
    }

    pub fn city() -> Self {
        // The original compares with > 1, so it takes two frames
        // to collect one pair. Each frame carries its full amplitude.
        Self {
            step: 1.,
            updates: 22050.,
            limit: 1.,
            trim: 0.5,
        }
    }
}

#[derive(Debug, Default)]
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

#[derive(Debug)]
pub struct Stage<V> {
    early: PositionedEarly,
    noise: noise::Stereo,
    late: LateMatrix,
    rate: Accumulator,
    color: Drift,
    excitation: f64,
    feedback: Drift,
    venue: std::marker::PhantomData<V>,
}

#[derive(Debug)]
pub struct Tuning {
    regen: f64,
    rate: Rate,
}

impl Drift {
    fn feedback() -> Self {
        Self {
            value: 0.0006,
            timer: 0,
        }
    }
}

impl<V: Venue> Default for Stage<V> {
    fn default() -> Self {
        Self {
            early: PositionedEarly::new(V::LENGTHS),
            noise: Default::default(),
            late: LateMatrix::new(V::LENGTHS),
            rate: Default::default(),
            color: Default::default(),
            excitation: 0.,
            feedback: Drift::feedback(),
            venue: std::marker::PhantomData,
        }
    }
}

impl<V: Venue> Stage<V> {
    pub fn reset(&mut self) {
        self.early.reset();
        self.noise = Default::default();
        self.late.reset();
        self.rate = Default::default();
        self.color = Default::default();
        self.excitation = 0.;
        self.feedback = Drift::feedback();
    }

    pub fn tune(&mut self, position: f32, regen: f32, rate: Rate) -> Tuning {
        self.early.set_position(position);
        Tuning {
            regen: (1.0 - (1.0 - f64::from(regen)).powf(3.0)) * V::MAX_FEEDBACK,
            rate,
        }
    }

    fn tail(&mut self, input: Frame, early: Frame, tuning: &Tuning) -> Frame {
        let seeds = &self.noise;
        let quiet = 1.0 - input[0].abs().max(input[1].abs()).min(1.0);

        let target = (tuning.regen + V::boost(quiet)).min(V::MAX_FEEDBACK);
        let color = self
            .color
            .advance(seeds.left, V::COLOR_PERIOD, V::COLOR_STEP, 0.0);
        let feedback =
            self.feedback
                .advance(seeds.right, V::FEEDBACK_PERIOD, V::FEEDBACK_STEP, target);
        let residual = array::from_fn(|ch| input[ch] - early[ch]);
        self.late.process(
            residual,
            feedback,
            V::VOLUME,
            V::topology(color * self.excitation),
        )
    }

    /// The two filters run on the late reflections and the return.
    /// Both room drift and excitation advance with this venue's clock.
    pub fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        mix: f32,
        tuning: &Tuning,
        [left, right]: [&mut [f64]; 2],
        (mut inner, mut outer): (impl FnMut(Frame) -> Frame, impl FnMut(Frame) -> Frame),
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.high_gain_input(*l, *r);
            let frame = self.process(dry, tuning, &mut inner, sample_rate);
            let frame = math::mix(dry, outer(frame), f64::from(mix));
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }

    fn process(
        &mut self,
        dry: Frame,
        tuning: &Tuning,
        filter: impl FnOnce(Frame) -> Frame,
        sample_rate: f64,
    ) -> Frame {
        let rate = &tuning.rate;
        // Guard noise is never a source of room tone. Preserve the original
        // color at normal levels, with a 125 ms release into quiet passages.
        // Only the injection changes. The random walk and tank run freely.
        let peak = dry[0].abs().max(dry[1].abs());
        let level = if peak < 1e-6 { 0. } else { (peak * 8.).min(1.) };
        self.excitation = noise::flush_tiny((self.excitation * (1. - 8. / sample_rate)).max(level));
        if let Some(input) = self
            .rate
            .accumulate(dry, rate.step, rate.limit, PhaseReset::Restart)
        {
            let early = self.early.first_at(input, rate.updates);
            let late = filter(self.tail(input, early, tuning));
            self.rate.push(array::from_fn(|ch| late[ch] + early[ch]));
        }
        self.rate.quadratic(rate.trim, -0.0625)
    }
}

/// The upstream averaging cursor stays on slot zero. Every other slot
/// remains silent, so each stage only divides the current frame by its length.
#[derive(Debug, Default)]
pub struct Darken(Frame);
impl Darken {
    pub fn process(&mut self, input: Frame, scale: f64, sensitivity: f64) -> Frame {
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
