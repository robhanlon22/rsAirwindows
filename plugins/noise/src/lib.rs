//! Noise · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Noise",
    "rsnois",
    &[
        Parameter::new("HighCut", 0.5),
        Parameter::new("LowCut", 0.5),
        Parameter::new("LShape", 0.5),
        Parameter::new("Decay", 1.0),
        Parameter::new("Distnc", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

use airwindows_dsp::noise::{UINT_MAX, Walk, WalkClock, smoothing_weights};
const SHAPES: [i32; 39] = [
    3, 3, 5, 7, 11, 13, 17, 19, 23, 27, 31, 53, 71, 113, 131, 173, 191, 233, 293, 311, 373, 419,
    431, 479, 541, 593, 613, 673, 719, 733, 797, 839, 907, 971, 1013, 1031, 1087, 1091, 1151,
];

#[derive(Default)]
struct Channel {
    walk: Walk,
    prior: [f64; 2],
    rumble: [f64; 2],
    surge: f64,
}
impl Channel {
    // Only the signal captured before HighCut moved needs extra damping.
    // A small envelope can also close the filter during a quiet note.
    fn lower_cutoff(&mut self, target: f64) {
        if (target * self.surge).powf(5.0) >= math::NEAR_DC {
            return;
        }
        for (prior, current) in self.prior.iter_mut().zip(&mut self.walk.filters) {
            *prior += std::mem::take(current);
        }
    }

    fn cutoff(&mut self, x: f64, seed: u32, target: f64, decay: f64) -> f64 {
        let draw = f64::from(seed) / UINT_MAX;
        if self.surge < x.abs() {
            self.surge = (self.surge + draw * (x.abs() - self.surge)).min(1.0);
        } else {
            self.surge = (self.surge - draw * (self.surge - x.abs()) * decay).max(0.0);
        }
        (target * self.surge).powf(5.0).min(1.0)
    }
    fn generate(&mut self, lane: usize, seed: u32, turn: bool, cutoff: f64, rumble: f64) -> f64 {
        self.walk.reverse();
        self.walk.step(seed, turn, cutoff, lane);
        let [a, b] = self.walk.filters;
        let tail = &mut self.prior[lane];
        if tail.abs() < 1.0e-30 {
            *tail = 0.0;
        } else {
            *tail = math::one_pole(*tail, 0.0, cutoff);
        }
        let x = (a + self.prior[0]) + (b + self.prior[1]);
        self.rumble[lane] = math::one_pole(self.rumble[lane], x, rumble);
        (x - (self.rumble[0] + self.rumble[1])) * (1.0 - rumble)
    }
}
#[derive(Default)]
struct State {
    clock: WalkClock,
    high_cut: f32,
    channels: [Channel; 2],
    lane: usize,
    noise: noise::Stereo,
}
impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[high, low, shape, decay, distance, wet] = params;
        let target = f64::from(high) * 3.5;
        if high < self.high_cut {
            for channel in &mut self.channels {
                channel.lower_cutoff(target);
            }
        }
        self.high_cut = high;
        let shape = SHAPES[(f64::from(shape) * 38.0) as usize];
        let low = (f64::from(low) * 22.0) as i32 + 1;
        let decay = 0.001 - (1.0 - (1.0 - f64::from(decay)).powf(3.0)) * 0.001;
        let decay = if decay == 0.001 { 0.1 } else { decay };
        let wet = f64::from(wet) * 0.01;
        let weights = smoothing_weights(f64::from(distance));
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let old = [self.noise.left, self.noise.right];
            self.noise.advance();
            let next = [self.noise.left, self.noise.right];
            let turn = self.clock.tick(&[170003, 17011, shape, low]);
            let frame = std::array::from_fn(|i| {
                let channel = &mut self.channels[i];
                let cutoff = channel.cutoff(dry[i], old[i], target, decay);
                let generated = channel.generate(self.lane, next[i], turn, cutoff, target * 0.005);
                let x = generated * wet + dry[i] * (1.0 - wet);
                let correction = x - channel.walk.smooth(x, &weights);
                x - correction
            });
            self.lane ^= 1;
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
