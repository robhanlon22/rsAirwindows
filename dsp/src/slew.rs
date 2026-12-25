//! Slew thresholds are derived from the single-precision control.
//! Sinew converts before subtraction, so it supplies its own limit.
//! The Slew4 family uses the second difference instead of a fixed threshold.

pub const MAX_DEPTH: usize = 9;

/// Round upwards to preserve the full two-period lookahead without
/// asking the host for input from a future frame.
pub fn lookahead(rate: f64) -> u32 {
    (2. * crate::math::scale(rate)).ceil() as u32
}

pub fn depth_scale(compres: f32) -> f64 {
    (f64::from(compres) * 0.95).powi(2) * 8.
}

/// Per-rate coefficients shared by both channels and all oversampling
/// phases. One 18-point window spans 75 host frames before interpolation at 192 kHz.
#[derive(Debug, Default)]
pub struct Timing {
    pub rate: f64,
    // A 17-tap fit starts at zero below 50 kHz. The shorter
    // high-rate fit reaches 12 taps even at 192 kHz.
    acceleration: crate::delay::Weights<17>,
    residual: f64,
    delay: usize,
    decay: f64,
    windows: [crate::delay::Weights<128>; MAX_DEPTH],
}

impl Timing {
    pub fn new(rate: f64) -> Self {
        let mut timing = Self::default();
        timing.prepare(rate);
        timing
    }

    /// Tune the nine FIRs in place, without putting a second bank on
    /// the callback stack. Signal reset does not invalidate the weights.
    pub fn prepare(&mut self, rate: f64) {
        if rate == self.rate {
            return;
        }
        let scale = crate::math::scale(rate);
        let delay = lookahead(rate);
        self.rate = rate;
        self.acceleration = crate::delay::Weights::with_moments(rate, 44100., [1., -2., 1.]);
        self.residual = f64::from(delay) - 2. * scale;
        self.delay = delay as usize;
        self.decay = 0.9_f64.powf(1. / scale);
        for (i, weights) in self.windows.iter_mut().enumerate() {
            *weights = crate::delay::Weights::with_moments(
                rate,
                44100.,
                std::iter::repeat_n(1., 2 * (i + 1)),
            );
        }
    }
}

#[derive(Debug, Default)]
pub struct Windows<const C: usize = 1>([crate::delay::Fir<128, C>; MAX_DEPTH]);

impl<const C: usize> Windows<C> {
    pub fn reset(&mut self) {
        for fir in &mut self.0 {
            *fir = Default::default();
        }
    }

    /// Each lane has its own history. Their shared cursor lets a
    /// single pass over the weights evaluate synchronous phases.
    #[inline]
    pub fn sums(&mut self, stage: usize, input: [f64; C], timing: &Timing) -> [f64; C] {
        if timing.rate == 44100. {
            self.0[stage].process(input, &timing.windows[stage])
        } else {
            self.0[stage].lanes(input, &timing.windows[stage])
        }
    }
}

impl Windows {
    /// Keep the input history warm without filtering a discarded output.
    #[inline]
    pub fn warm(&mut self, stage: usize, input: f64) {
        self.0[stage].push([input]);
    }

    /// Evaluate the full sum, leaving reciprocal rounding to the caller.
    #[inline]
    pub fn sum(&mut self, stage: usize, input: f64, timing: &Timing) -> f64 {
        self.sums(stage, [input], timing)[0]
    }
}

/// Measure the second difference on a fixed timeline; the envelope and
/// every downstream stage still advance once per incoming host frame.
#[derive(Debug, Default)]
pub struct Curvature {
    samples: [f64; 16],
    previous: f64,
    envelope: f64,
}

impl Curvature {
    #[inline]
    pub fn push(&mut self, input: f64, amount: f64, timing: &Timing) -> (f64, f64) {
        let delayed = if timing.delay == 0 {
            input
        } else {
            self.samples[timing.delay - 1]
        };
        let change = if timing.delay == 2 {
            ((input - self.samples[0]) - (self.samples[0] - delayed)).abs()
        } else {
            // Align the rectified detector with the host's rounded-up
            // lookahead. Interpolating the unrectified difference here
            // would attenuate the very frequencies that engage it most.
            let detected = timing.acceleration.differences(input, &self.samples).abs();
            let change = detected + (self.previous - detected) * timing.residual;
            self.previous = detected;
            change
        };
        self.samples.copy_within(..15, 1);
        self.samples[0] = input;
        // The original adds the absolute change before multiplying by
        // 0.9. Its steady response is 9 times a constant change.
        let level = if timing.delay == 2 {
            (self.envelope + change) * 0.9
        } else {
            self.envelope * timing.decay + change * (9. * (1. - timing.decay))
        };
        self.envelope = if level < f64::MIN_POSITIVE { 0. } else { level };
        let depth = if self.envelope >= std::f64::consts::FRAC_PI_2 {
            amount
        } else {
            self.envelope.sin() * amount
        };
        (delayed, depth.min(MAX_DEPTH as f64))
    }
}

pub fn threshold(amount: f32, scale: f64) -> f64 {
    f64::from(1.0 - amount).powf(4.0) / scale
}

pub fn thresholds(amount: f32, rate: f64) -> [f64; 10] {
    let mut limit = threshold(amount, crate::math::scale(rate));
    let mut stages = [0.0; 10];
    for stage in stages.iter_mut().rev() {
        *stage = limit;
        limit *= std::f64::consts::GOLDEN_RATIO;
    }
    stages
}

pub fn limit(input: f64, previous: f64, change: f64, threshold: f64) -> f64 {
    if change > threshold {
        previous + threshold
    } else if -change > threshold {
        previous - threshold
    } else {
        input
    }
}

/// A velocity-limited output following the line through consecutive
/// inputs. If a steep input crosses the approaching output within the
/// interval, the output changes direction at the intersection. Treating
/// the whole interval as a step toward its endpoint folds treble into
/// slow oscillation, especially around one third of the sample rate.
#[derive(Debug, Default)]
pub struct Follower {
    input: f64,
    output: f64,
}

impl Follower {
    #[inline]
    pub fn advance(&mut self, input: f64, bound: f64) -> f64 {
        let start = std::mem::replace(&mut self.input, input);
        let change = input - start;
        let gap = start - self.output;
        self.output =
            if change.abs() > bound && ((gap < 0. && change > 0.) || (gap > 0. && change < 0.)) {
                // Solve start + t * change = output - t * signed_bound.
                let first = (gap.abs() / (change.abs() + bound)).min(1.);
                self.output + bound.copysign(change) * (1. - 2. * first)
            } else {
                limit(input, self.output, input - self.output, bound)
            };
        self.output
    }

    #[inline]
    pub fn sinew(&mut self, input: f64, bound: f64) -> f64 {
        let output = self.advance(input, bound * (self.output * self.output).cos());
        self.output = output.clamp(-1., 1.);
        output
    }
}

#[derive(Debug, Default)]
pub struct Stage {
    last: [f64; 2],
    memory: [f64; 2],
}

#[derive(Debug)]
#[non_exhaustive]
pub enum Curve {
    Platinum,
    Halo(f64),
}

impl Stage {
    pub fn attenuate(&mut self, ch: usize, gain: f64) {
        self.last[ch] = crate::noise::flush_tiny(self.last[ch] * gain);
        self.memory[ch] = crate::noise::flush_tiny(self.memory[ch] * gain);
    }

    pub fn predict(&mut self, input: [f64; 2], limit: f64, curve: &Curve) -> [f64; 2] {
        std::array::from_fn(|ch| {
            let last = self.last[ch];
            let distance = last - self.memory[ch];
            let predicted = distance * 0.6180339887498949;
            let mut sample = input[ch];
            let rise = match *curve {
                Curve::Platinum => 0.156,
                Curve::Halo(halo) => halo,
            };
            if sample - last - predicted > limit {
                sample = last - distance * rise + limit * (1.0 - rise);
            }
            // Recheck the updated sample. The falling edge follows a different slope.
            if -(sample - last - predicted) > limit {
                sample = match *curve {
                    Curve::Platinum => last - distance * 0.2 - limit * 0.8,
                    Curve::Halo(halo) => {
                        last - distance * halo * 0.78 - limit * (1.0 - halo * 0.78)
                    }
                };
            }
            self.memory[ch] = last * (1.0 - rise);
            self.last[ch] = sample;
            sample
        })
    }
}

pub fn sinew(input: f64, previous: f64, threshold: f64, unchanged: f64) -> f64 {
    let amount = threshold * (previous * previous).cos();
    limit(unchanged, previous, input - previous, amount)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_output_can_reverse_within_one_interval() {
        // Rise halfway to +2 then cross back toward -2. Splitting a
        // linear segment into any number of parts gives the same result.
        for subdivisions in [1, 2, 5, 17, 140] {
            let count = f64::from(subdivisions);
            let mut f = Follower::default();
            assert_eq!(f.advance(2., 1.), 1.);
            let mut y = 1.;
            for i in 1..=subdivisions {
                y = f.advance(2. - 4. * f64::from(i) / count, 1. / count);
            }
            // 1+t=2-4t at t=0.2, leaving 0.8 units for descent.
            assert!((y - 0.4).abs() < 1e-13);
            assert_eq!(f.advance(0., 0.), y);
        }
    }

    #[test]
    fn zero_slew_holds_the_previous_value_until_the_limit_opens() {
        // The GoldenSlew entry in Airwindopedia describes sample-and-hold
        // at maximum. EverySlew also holds the signal when Halo is zero.
        for rate in [44_100., 192_000.] {
            let closed = threshold(1., crate::math::scale(rate));
            let open = threshold(0., crate::math::scale(rate));
            let held = [0.125, -0.125];
            let mut stage = Stage::default();
            let curve = Curve::Halo(0.);
            assert_eq!(stage.predict(held, open, &curve), held);
            for step in thresholds(1., rate) {
                assert_eq!(step, closed);
                for previous in held {
                    assert_eq!(limit(0., previous, -previous, step), previous);
                    assert_eq!(sinew(0., previous, step, 0.), previous);
                }
                assert_eq!(stage.predict([0.; 2], step, &curve), held);
            }
            assert_eq!(stage.predict([0.; 2], open, &curve), [0.; 2]);
        }
    }

    #[test]
    fn windows_advance_through_two_full_periods() {
        let mut timing = Timing::default();
        let mut windows = Windows::default();
        for rate in [
            44100., 44100.1, 48000., 49000., 50000., 53000., 56000., 60000., 64000., 88200.,
            96000., 192000.,
        ] {
            timing.prepare(rate);
            windows.reset();
            for stage in 0..MAX_DEPTH {
                assert_eq!(windows.sum(stage, 0., &timing), 0.);
            }
            let slope: [f64; 17] = std::array::from_fn(|i| i as f64 * 0.125);
            assert!(timing.acceleration.differences(slope[0], &slope[1..]).abs() < 1e-13);
            for position in 0..=10_080 {
                for stage in 0..MAX_DEPTH {
                    let sum = windows.sum(stage, f64::from(position), &timing);
                    if position > 80 {
                        let width = 2. * (stage + 1) as f64;
                        let expected =
                            width * (f64::from(position) - (width - 1.) * 0.5 * (rate / 44100.));
                        assert!((sum - expected).abs() < 1e-9);
                    }
                }
            }
        }
    }

    #[test]
    fn curvature_reads_the_declared_lookahead_before_rotating_history() {
        for rate in [0., 44100., 44100.1, 48000., 88200., 96000., 192000.] {
            let mut detector = Curvature::default();
            let timing = Timing::new(rate);
            let delay = lookahead(rate) as usize;
            for i in 0..128 {
                let input = if i == 17 { -0.25 } else { 0. };
                let (delayed, depth) = detector.push(input, 4., &timing);
                assert_eq!(delayed, if i == 17 + delay { -0.25 } else { 0. });
                assert!(depth.is_finite());
            }
        }
    }

    #[test]
    fn steady_input_lets_the_detector_reach_zero() {
        let mut detector = Curvature::default();
        let scale = depth_scale(1.);
        let timing = Timing::new(192000.);
        for _ in 0..40_000 {
            detector.push(0.125, scale, &timing);
        }
        assert_eq!(detector.envelope, 0.0);
        assert_eq!(detector.push(0.125, scale, &timing), (0.125, 0.0));
        assert!(detector.push(-0.125, scale, &timing).1 > 0.0);
    }
}
