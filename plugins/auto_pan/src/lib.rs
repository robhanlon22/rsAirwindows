//! AutoPan · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clock, math, noise};
use std::f64::consts::{PI, TAU};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 4, 0b1100>, metadata::METADATA);

// Start the first half-cycle at the same lower bound used by
// every subsequent cycle. The random speed changes only on wrap.
const MIN_SPEED: f64 = 0.4294967295;

#[derive(Debug)]
struct State {
    phase: f64,
    interval: clock::Interval,
    offset: airwindows_dsp::ramp::Crossfade<f64>,
    previous: f64,
    seed: u32,
    speed: f64,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            phase: 3.,
            interval: clock::Interval::default(),
            offset: Default::default(),
            previous: 3.,
            seed: noise::Stereo::default().left,
            speed: MIN_SPEED,
            noise: noise::Stereo::default(),
        }
    }
}

impl State {
    fn advance(&mut self, increment: f64, rate: f64) -> f64 {
        if self.interval.advance_from_origin(rate) {
            self.previous = self.phase;
            self.phase += self.speed * increment;
            if self.phase > TAU {
                self.phase = 0.0;
                self.speed = MIN_SPEED + f64::from(self.seed) * 6.18e-11;
                self.previous -= TAU;
            }
            noise::xorshift(&mut self.seed);
        }
        self.phase + (self.previous - self.phase) * self.interval.remaining()
    }
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [rate, phase, wide, wet] = params.map(f64::from);
        let increment = rate.powf(4.0) * 0.01;
        let offset = PI + phase * TAU;
        let pan_law = 1.0 - wide * wide;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let pan = self.advance(increment, sample_rate);
            let a = dry[0] * (pan.sin() + 1.0);
            // Offset is circular. The endpoints −180° and +180°
            // have the same gain, even while the oscillator moves.
            let (from, to, mix) = self.offset.advance(offset, sample_rate);
            let mut right = (pan + from).sin();
            if from != to {
                right = right * (1. - mix) + (pan + to).sin() * mix;
            }
            let b = dry[1] * (right + 1.0);
            let mid = (a + b) * pan_law;
            let side = a - b;
            let panned = [(mid + side) / 4.0, (mid - side) / 4.0];
            [*l, *r] = self.noise.output(math::mix(dry, panned, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_sweep_starts_at_the_normal_speed_after_reset_too() {
        let mut state = State::default();
        for _ in 0..2 {
            let controls = [1., 0.5, 0., 1.];
            let mut left = [0.25; 764];
            let mut right = left;
            state.render(Precision::Double, 44_100., &controls, &mut left, &mut right);
            assert!((state.phase - (3. + 764. * 0.004294967295)).abs() < 1e-12);
            assert!(left.windows(2).all(|p| (p[1] - p[0]).abs() < 0.001));
            state.render(
                Precision::Double,
                44_100.,
                &controls,
                &mut [0.25],
                &mut [0.25],
            );
            assert_eq!(state.phase, 0.);
            assert!((0.429..0.696).contains(&state.speed));
            state.reset();
        }
    }
}
