//! Holt's linear trend forecast. Each pole predicts from the previous
//! sample and previous trend before committing either new value.
use crate::{math, stages};

#[derive(Debug, Default)]
struct Pole {
    sample: f64,
    trend: f64,
}

impl Pole {
    fn process(&mut self, input: f64, alpha: f64, beta: f64) -> f64 {
        let trend = beta * (input - self.sample) + (0.999 - beta) * self.trend;
        let forecast = self.sample + self.trend;
        self.sample = alpha * input + (0.999 - alpha) * forecast;
        self.trend = trend;
        // A long extrapolation followed by a fast trend update can feed
        // the previous forecast back with increasing amplitude. Rescale
        // both coordinates together before carrying them to the next frame.
        let peak = self.sample.abs().max(self.trend.abs());
        if peak > 64.0 {
            let scale = 64.0 / peak;
            self.sample *= scale;
            self.trend *= scale;
        }
        self.sample
    }
}

#[derive(Debug)]
pub struct Cascade<const N: usize> {
    poles: [[Pole; 2]; N],
    alpha: f64,
    beta: f64,
    weights: [f64; N],
    depth: stages::Depth<N>,
}

impl<const N: usize> Default for Cascade<N> {
    fn default() -> Self {
        Self {
            poles: std::array::from_fn(|_| Default::default()),
            alpha: 0.0,
            beta: 0.0,
            weights: [0.0; N],
            depth: Default::default(),
        }
    }
}

impl<const N: usize> Cascade<N> {
    pub fn tune(
        &mut self,
        frequency: f64,
        resonance: f64,
        depth: f64,
        minimum_trend: f64,
        frames: usize,
    ) {
        let base = (frequency.powf(4.0) + 1e-05).min(1.0);
        self.beta = base * resonance.powf(2.0) + minimum_trend;
        self.alpha = (base + (1.0 - self.beta) * frequency.powf(3.0)).min(1.0);
        self.weights = math::stage_mix(depth);
        self.depth
            .advance(stages::count(&self.weights), frames, |i| {
                self.poles[i] = Default::default();
            });
    }

    #[inline]
    pub fn process(&mut self, mut frame: [f64; 2]) -> [f64; 2] {
        let count = self.depth.active_count();
        for (poles, wet) in self.poles[..count].iter_mut().zip(self.weights) {
            // Only the last active pole can be fractional. Its dry side
            // is the preceding pole's output, never the strip input.
            for (x, pole) in frame.iter_mut().zip(poles) {
                let next = pole.process(*x, self.alpha, self.beta);
                *x = next * wet + *x * (1.0 - wet);
            }
        }
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alternating_short_and_long_forecasts_remain_finite() {
        let mut cascade = Cascade::<4>::default();
        for i in 0..2048 {
            let high = i % 2 == 0;
            let v = f64::from(if high { 0.99_f32 } else { 0.01_f32 });
            let length = if high { 1 } else { 3 };
            cascade.tune(v, v, v, 1e-05, length);
            for _ in 0..length {
                let x = if high { 0.125 } else { -0.25 };
                let frame = cascade.process([x, x * (-0.75)]);
                assert!(frame.iter().all(|x| x.abs() <= 64.0), "block {i}");
            }
        }
    }

    #[test]
    fn fractional_mix_keeps_unmixed_history_and_pauses_inactive_poles() {
        let mut cascade = Cascade::<4>::default();
        cascade.tune(0.4, 0.3, 0.375, 1e-05, 1);
        let output = cascade.process([1.0, -1.0]);
        let first = cascade.poles[0][0].sample;
        let second = cascade.poles[1][0].sample;
        assert_eq!(output[0], second * 0.5 + first * 0.5);
        assert_eq!(cascade.poles[2][0].sample, 0.0);
        cascade.tune(0.4, 0.3, 0.25, 1e-05, 1);
        cascade.process([0.0; 2]);
        assert_eq!(cascade.poles[1][0].sample, second);
    }
}
