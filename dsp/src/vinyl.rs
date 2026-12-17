//! Fractional moving averages of audio or sample-to-sample velocity.
use crate::{Precision, noise, stages};
pub fn weights<const N: usize>(width: f64) -> [f64; N] {
    window(width, width)
}

/// Weight successive taps until the span is exhausted. Aura increases
/// the support without changing the divisor when its wet amount rises.
pub fn window<const N: usize>(span: f64, divisor: f64) -> [f64; N] {
    let mut remaining = span;
    std::array::from_fn(|_| {
        let tap = remaining.min(1.0);
        remaining -= tap;
        tap / divisor
    })
}

#[derive(Debug, Default)]
pub struct MovingAverage<const N: usize>([f64; N])
where
    [f64; N]: Default;

impl<const N: usize> MovingAverage<N>
where
    [f64; N]: Default,
{
    /// Scale all stored samples together before the next update.
    pub fn attenuate(&mut self, gain: f64) {
        debug_assert!((0.0..=1.0).contains(&gain));
        for tap in &mut self.0 {
            *tap = noise::flush_tiny(*tap * gain);
        }
    }

    #[inline]
    pub fn push(&mut self, sample: f64, weights: &[f64; N]) -> f64 {
        const { assert!(N > 0) };
        self.0.rotate_right(1);
        self.0[0] = sample;
        let mut result = sample * weights[0];
        for (&value, &weight) in self.0[1..].iter().zip(&weights[1..]) {
            result += value * weight;
        }
        result
    }
}

#[derive(Debug, Default)]
pub struct Groove<const N: usize>
where
    [f64; N]: Default,
{
    previous: f64,
    velocity: MovingAverage<N>,
}

impl<const N: usize> Groove<N>
where
    [f64; N]: Default,
{
    fn attenuate(&mut self, gain: f64) {
        self.previous = noise::flush_tiny(self.previous * gain);
        self.velocity.attenuate(gain);
    }

    pub fn correction(&mut self, sample: f64, weights: &[f64; N]) -> f64 {
        let delta = sample - self.previous;
        self.previous = sample;
        delta - self.velocity.push(delta, weights)
    }
}

/// GrooveWear and CrunchyGrooveWear differ in the blend at each stage.
#[derive(Debug, Default)]
pub struct Wear {
    stages: [[Groove<20>; 2]; 4],
    depth: stages::StereoDepth<4>,
    noise: noise::Stereo,
}

impl Wear {
    pub fn process(
        &mut self,
        precision: Precision,
        wear: f64,
        mix: [f64; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let weights = weights(wear.powf(2.0) * 19.0 + 1.0);
        let stages = self.depth.active(
            &mut self.stages,
            stages::count(&mix),
            [left, right],
            Groove::attenuate,
        );
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.input(*l, *r);
            for (stage, wet) in stages.iter_mut().zip(mix) {
                frame = std::array::from_fn(|i| {
                    let dry = frame[i];
                    let worn = dry - stage[i].correction(dry, &weights);
                    worn * wet + dry * (1. - wet)
                });
            }
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Groove, weights};
    #[test]
    fn fractional_window_weights_the_oldest_velocity() {
        let taps = weights::<4>(2.5);
        assert_eq!(taps, [0.4, 0.4, 0.2, 0.0]);
        let mut groove = Groove::default();
        assert_eq!(groove.correction(1.0, &taps), 0.6);
        assert_eq!(groove.correction(1.0, &taps), -0.4);
        assert_eq!(groove.correction(1.0, &taps), -0.2);
    }
}
