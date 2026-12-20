//! Fractional moving averages of audio or sample-to-sample velocity.
use crate::{
    Precision,
    delay::{Fir, Weights},
    noise, stages,
};

/// Acceleration and ToVinyl4 compare two adjacent slopes, then hold
/// the peak for exactly three detector ticks. Their coupled nonlinear
/// histories run at the original 44.1 kHz on every host.
#[derive(Debug, Default)]
pub struct Limiter {
    samples: [f64; 2],
    history: [f64; 2],
    previous: f64,
}

impl Limiter {
    pub fn limit(&mut self, x: f64, intensity: f64) -> (f64, f64) {
        let [previous, older] = self.samples;
        self.samples = [x, previous];
        let smooth = (older + previous + x) / 3.;
        let delta = x - previous;
        let slope = delta / 1.3;
        let acceleration = (delta * slope - (previous - older) * slope).abs();
        let sense = acceleration * (intensity * intensity);
        let [first, second] = self.history;
        self.history = [sense, first];
        let peak = sense.max(first).max(second).min(1.);
        (x * (1. - peak) + smooth * peak, peak)
    }

    pub fn smooth(&mut self, x: f64, sense: f64) -> f64 {
        let amount = sense / 2.;
        let previous = std::mem::replace(&mut self.previous, x);
        previous * amount + x * (1. - amount)
    }
}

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
    pub fn correction(&mut self, sample: f64, weights: &[f64; N]) -> f64 {
        let delta = sample - self.previous;
        self.previous = sample;
        delta - self.velocity.push(delta, weights)
    }
}

/// GrooveWear and CrunchyGrooveWear differ in the blend at each stage.
#[derive(Debug, Default)]
pub struct Wear {
    stages: [[Fir<128, 1>; 2]; 4],
    depth: stages::StereoDepth<4>,
    noise: noise::Stereo,
}

impl Wear {
    pub fn process(
        &mut self,
        precision: Precision,
        rate: f64,
        wear: f64,
        mix: [f64; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.process_projected(precision, wear, mix, left, right, |coefficients| {
            Weights::audio(rate, 44100., coefficients)
        });
    }

    pub fn segments<'a>(
        &mut self,
        precision: Precision,
        rate: f64,
        segments: impl ExactSizeIterator<Item = crate::ramp::Segment<'a, 2>>,
        mix: impl Fn(f64) -> [f64; 4],
    ) {
        let mut project = Weights::audio_curve(rate, 44100., segments.len());
        for (params, left, right) in segments {
            let [wear, amount] = params.map(f64::from);
            self.process_projected(precision, wear, mix(amount), left, right, &mut project);
        }
    }

    fn process_projected(
        &mut self,
        precision: Precision,
        wear: f64,
        mix: [f64; 4],
        left: &mut [f64],
        right: &mut [f64],
        project: impl FnOnce([f64; 21]) -> Weights<128>,
    ) {
        // The sum of n successive velocities telescopes to x[0]-x[n].
        // Preserve that interval, including the fractional last velocity,
        // instead of differentiating at the host rate.
        let width = wear.powf(2.0) * 19.0 + 1.0;
        let n = width as usize;
        let mut response = [0.; 21];
        response[0] = 1. - 1. / width;
        response[1] = -1.;
        response[n] += (1. - width.fract()) / width;
        if n < 20 {
            response[n + 1] = width.fract() / width;
        }
        let weights = project(response);
        let stages = self.depth.active(
            &mut self.stages,
            stages::count(&mix),
            [left, right],
            Fir::attenuate,
        );
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.input(*l, *r);
            for (stage, wet) in stages.iter_mut().zip(mix) {
                frame = std::array::from_fn(|i| {
                    let dry = frame[i];
                    let worn = dry - stage[i].process([dry], &weights)[0];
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
    fn velocity_windows_preserve_the_passband_between_common_rates() {
        use std::f64::consts::TAU;
        for (control, hz) in [(0.32, 12_630.), (0.57, 2_780.), (0.68, 2_790.)] {
            let level = |rate: usize| {
                let n = rate / 10;
                let mut l: Vec<_> = (0..2 * n)
                    .map(|i| 0.1 * (TAU * hz * i as f64 / rate as f64).sin())
                    .collect();
                let mut r = l.clone();
                super::Wear::default().process(
                    crate::Precision::Double,
                    rate as f64,
                    control,
                    [0.5; 4],
                    &mut l,
                    &mut r,
                );
                l[n..].iter().map(|x| x * x).sum::<f64>() / n as f64
            };
            let db = 10. * (level(50_000) / level(44_100)).log10();
            assert!(db.abs() < 0.1, "{hz}, {db}");
        }
    }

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
