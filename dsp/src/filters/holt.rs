//! Holt's linear trend forecast. Each pole predicts from the previous
//! sample and previous trend before committing either new value.
use super::retune::upstream_gain;
use crate::{math, noise, stages};

// Both control paths retain this much of the previous forecast.
const DECAY: f64 = 0.999;

#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct Forecast {
    alpha: f64,
    beta: f64,
}

impl Forecast {
    fn new(frequency: f64, resonance: f64, minimum_trend: f64) -> Self {
        let base = (frequency.powf(4.0) + 1e-05).min(1.0);
        let beta = base * resonance.powf(2.0) + minimum_trend;
        let alpha = (base + (1.0 - beta) * frequency.powf(3.0)).min(1.0);
        Self { alpha, beta }
    }

    #[inline]
    fn process(self, [left, right]: &mut [Pole; 2], frame: [f64; 2]) -> [f64; 2] {
        [left.process(frame[0], self), right.process(frame[1], self)]
    }

    // For a unit delay z, the transfer function has numerator
    // alpha + decay*(beta - alpha)*z and denominator
    // 1 - (2*decay - alpha - beta)*z + decay*(decay - alpha)*z².
    // Evaluate its magnitude with u = |1 - z|². Using the DC value
    // directly avoids subtracting nearly equal terms at low cutoffs.
    fn boost_at(self, u: f64) -> f64 {
        let Self { alpha, beta } = self;
        let lag = DECAY * (beta - alpha);
        let pole = DECAY * (DECAY - alpha);
        let dc = (1.0 - DECAY) * (1.0 - DECAY + alpha) + beta;
        let numerator = (alpha + lag).powi(2) - alpha * lag * u;
        let denominator =
            (dc - 0.5 * (1.0 + pole) * u).powi(2) + (1.0 - pole).powi(2) * u * (1.0 - 0.25 * u);
        (numerator / denominator).sqrt().max(1.0)
    }
}

#[derive(Debug, Default)]
struct Pole {
    sample: f64,
    trend: f64,
}

impl Pole {
    fn process(&mut self, input: f64, Forecast { alpha, beta }: Forecast) -> f64 {
        let trend = beta * (input - self.sample) + (DECAY - beta) * self.trend;
        let forecast = self.sample + self.trend;
        self.sample = alpha * input + (DECAY - alpha) * forecast;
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

/// A stereo bank with every pole fully engaged. Weight uses this path
/// directly, while Holt mixes the last active pole at variable depth.
#[derive(Debug)]
pub struct FixedDepth<const N: usize> {
    poles: [[Pole; 2]; N],
    forecast: Forecast,
}

impl<const N: usize> Default for FixedDepth<N> {
    fn default() -> Self {
        Self {
            poles: std::array::from_fn(|_| Default::default()),
            forecast: Forecast::default(),
        }
    }
}

impl<const N: usize> FixedDepth<N> {
    /// Weight has no minimum trend or offset on its fourth-power tuning.
    pub fn tune(&mut self, frequency: f64, resonance: f64) {
        let base = frequency.powf(4.);
        let beta = base * resonance.powf(2.);
        let alpha = base + (1. - beta) * frequency.powf(3.);
        self.retune(Forecast { alpha, beta }, [1.; N]);
    }

    fn retune(&mut self, next: Forecast, weights: [f64; N]) {
        let previous = std::mem::replace(&mut self.forecast, next);
        if previous.beta == 0.0 || previous == next {
            return;
        }
        // A slower forecast extrapolates the stored trend for longer.
        // Its normalized slope is proportional to trend / sqrt(beta).
        let slope = (next.beta / previous.beta).sqrt().min(1.0);
        // At alpha = 0 the free oscillation has |1 - z|² = beta / decay.
        // Earlier stages feed that frequency into every stage after them.
        let frequency = next.beta / DECAY;
        let old = previous.boost_at(frequency);
        let new = next.boost_at(frequency);
        let mut gain = 1.0;
        for (pair, wet) in self.poles.iter_mut().zip(weights).rev() {
            for pole in pair {
                pole.trend *= slope * gain;
                pole.sample *= gain;
                // A skipped pole can be retuned many times before its next
                // input or release. Bound both coordinates on each retune.
                if wet == 0.0 {
                    pole.trend = noise::flush_tiny(pole.trend);
                    pole.sample = noise::flush_tiny(pole.sample);
                }
            }
            gain *= upstream_gain(old, new, wet);
        }
    }

    #[inline]
    pub fn process(&mut self, mut frame: [f64; 2]) -> [f64; 2] {
        for pair in &mut self.poles {
            frame = self.forecast.process(pair, frame);
        }
        frame
    }
}

/// A variable-depth forecast with one partially engaged pole at most.
#[derive(Debug, Default)]
pub struct Cascade<const N: usize> {
    bank: FixedDepth<N>,
    last_wet: f64,
    depth: stages::StereoDepth<N>,
}

impl<const N: usize> Cascade<N> {
    /// Tune once per block, before denormal protection replaces silent input.
    /// Both channels must cover the frames passed to [`Self::process`].
    pub fn tune(
        &mut self,
        frequency: f64,
        resonance: f64,
        depth: f64,
        minimum_trend: f64,
        input: [&[f64]; 2],
    ) {
        let weights = math::stage_mix(depth);
        self.bank
            .retune(Forecast::new(frequency, resonance, minimum_trend), weights);
        let count = stages::count(&weights);
        self.last_wet = weights[..count].last().copied().unwrap_or(0.);
        self.depth
            .active(&mut self.bank.poles, count, input, |pole, gain| {
                pole.sample = noise::flush_tiny(pole.sample * gain);
                pole.trend = noise::flush_tiny(pole.trend * gain);
            });
    }

    #[inline]
    pub fn process(&mut self, mut frame: [f64; 2]) -> [f64; 2] {
        let count = self.depth.active_count();
        let Some((last, full)) = self.bank.poles[..count].split_last_mut() else {
            return frame;
        };
        let forecast = self.bank.forecast;
        for pair in full {
            frame = forecast.process(pair, frame);
        }
        // Only the last active pole can be fractional. Its dry side
        // is the preceding pole's output, never the strip input.
        math::mix(frame, forecast.process(last, frame), self.last_wet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retuning_skipped_forecasts_never_produces_subnormal_history() {
        fn check<const N: usize>(lo: f64, hi: f64, minimum: f64) {
            let mut cascade = Cascade::<N>::default();
            let mut guard = noise::Stereo::default();
            let silence = &[0.; stages::HISTORY_FRAMES];
            cascade.tune(1., hi, 1., minimum, [silence; 2]);
            for _ in silence {
                cascade.process(guard.input(0., 0.));
                guard.advance();
            }
            // Repeatedly vary the slope while no poles are selected. No
            // active input can replenish the shrinking trend in this gap.
            for step in 0..512 {
                let (frequency, resonance) = if step % 2 == 0 { (0., lo) } else { (1., hi) };
                cascade.tune(frequency, resonance, 0., minimum, [&[0.]; 2]);
                for pole in cascade.bank.poles.iter().flatten() {
                    assert!(
                        !pole.sample.is_subnormal() && !pole.trend.is_subnormal(),
                        "{N} poles, step {step}, {pole:?}"
                    );
                }
            }
        }
        check::<4>(0., 1., 1e-5);
        check::<8>(0.12, 0.27, 0.);
    }
    #[test]
    fn each_forecast_contracts_on_silence_in_normalized_units() {
        // Measure both columns of the one-frame map in coordinates
        // (sample, trend * sqrt(DECAY / beta)). If I - MᵀM is positive
        // definite, no linear combination of them can gain energy.
        for freq in 0..=100 {
            for control in 0..=50 {
                let resonance = f64::from(control) / 50.;
                for (r, minimum) in [(resonance, 1e-5), (resonance * 0.15 + 0.12, 0.)] {
                    let forecast = Forecast::new(f64::from(freq) / 100., r, minimum);
                    let unit = (forecast.beta / DECAY).sqrt();
                    let apply = |sample, trend| {
                        let mut pole = Pole { sample, trend };
                        pole.process(0., forecast);
                        [pole.sample, pole.trend / unit]
                    };
                    let [a, b] = apply(1., 0.);
                    let [c, d] = apply(0., unit);
                    let first = 1. - a * a - b * b;
                    let second = 1. - c * c - d * d;
                    let cross = a * c + b * d;
                    assert!(first > 0. && first * second > cross * cross, "{forecast:?}");
                }
            }
        }
    }

    #[test]
    fn changing_the_forecast_cannot_increase_a_poles_energy() {
        let energy = |filter: &Cascade<1>| {
            let state = &filter.bank.poles[0][0];
            state.sample.powi(2) + state.trend.powi(2) * DECAY / filter.bank.forecast.beta
        };
        for (r, minimum) in [(1., 1e-5), (0.12, 0.), (0.27, 0.)] {
            let mut filter = Cascade::<1>::default();
            filter.tune(1., r, 1., minimum, [&[0.125], &[-0.25]]);
            filter.process([0.125, -0.25]);
            for f in [0., 0.9, 0.1, 0.75, 0.0001, 1.] {
                let before = energy(&filter);
                filter.tune(f, r, 1., minimum, [&[0.]; 2]);
                assert!(energy(&filter) <= before * (1. + 1e-12));
                assert!(energy(&filter) > 0.);
                filter.process([0.; 2]);
            }
        }
    }

    #[test]
    fn fixed_depth_uses_the_unshifted_tuning_at_every_pole() {
        let mut filter = FixedDepth::<8>::default();
        let frequency = 0.25_f64;
        let base = frequency.powi(4);
        let beta = base * 0.25_f64.powi(2);
        let alpha = base + (1. - beta) * frequency.powi(3);
        filter.tune(frequency, 0.25);
        assert_eq!(filter.forecast, Forecast { alpha, beta });
        let first = filter.process([1., -1.]);
        let expected = (0..8).fold(1., |v, _| v * alpha);
        assert_eq!(first, [expected, -expected]);
        let before = filter.poles[7][0].trend;
        filter.tune(frequency * 0.5, 0.25);
        // Halving frequency divides beta by 16, and trend by four.
        assert_eq!(filter.poles[7][0].trend, before * 0.25);
    }

    #[test]
    fn alternating_short_and_long_forecasts_remain_finite() {
        let mut cascade = Cascade::<4>::default();
        for i in 0..2048 {
            let high = i % 2 == 0;
            let v = f64::from(if high { 0.99_f32 } else { 0.01_f32 });
            let length = if high { 1 } else { 3 };
            let x = if high { 0.125 } else { -0.25 };
            let input = [x; 3];
            let right = [x * -0.75; 3];
            cascade.tune(v, v, v, 1e-05, [&input[..length], &right[..length]]);
            for _ in 0..length {
                let frame = cascade.process([x, x * (-0.75)]);
                assert!(frame.iter().all(|x| x.abs() <= 64.0), "block {i}");
            }
        }
    }

    #[test]
    fn fractional_mix_keeps_unmixed_history_and_pauses_inactive_poles() {
        let mut cascade = Cascade::<4>::default();
        cascade.tune(0.4, 0.3, 0.375, 1e-05, [&[1.], &[-1.]]);
        let output = cascade.process([1.0, -1.0]);
        let first = cascade.bank.poles[0][0].sample;
        let second = cascade.bank.poles[1][0].sample;
        assert_eq!(output[0], second * 0.5 + first * 0.5);
        assert_eq!(cascade.bank.poles[2][0].sample, 0.0);
        cascade.tune(0.4, 0.3, 0.25, 1e-05, [&[0.]; 2]);
        cascade.process([0.0; 2]);
        assert_eq!(cascade.bank.poles[1][0].sample, second);
    }
}
