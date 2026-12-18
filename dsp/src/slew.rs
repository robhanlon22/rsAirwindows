//! Slew thresholds are derived from the single-precision control.
//! Sinew converts before subtraction, so it supplies its own limit.
//! The Slew4 family uses the second difference instead of a fixed threshold.

pub const MAX_DEPTH: usize = 9;

/// Advance each even-width window once per host frame. Both channels
/// and all oversampling phases use the same slots for that frame.
#[inline]
pub fn advance_windows(cursors: &mut [usize; MAX_DEPTH]) {
    for (stage, cursor) in cursors.iter_mut().enumerate() {
        *cursor += 1;
        if *cursor == 2 * (stage + 1) {
            *cursor = 0;
        }
    }
}

pub fn depth_scale(compres: f32, rate: f64) -> f64 {
    (f64::from(compres) * 0.95).powi(2) * 8.0 * crate::math::scale(rate)
}

/// Measure curvature two samples ahead of the signal entering Slew4's
/// moving averages. Each oversampling phase has its own host-rate detector.
#[derive(Debug, Default)]
pub struct Curvature {
    recent: f64,
    delayed: f64,
    envelope: f64,
}

impl Curvature {
    pub fn push(&mut self, input: f64, scale: f64) -> (f64, f64) {
        let change = (input - self.recent) - (self.recent - self.delayed);
        // On DC the last few subnormals otherwise round back to
        // themselves forever. Stop before multiplying into that range.
        let level = self.envelope + change.abs();
        self.envelope = if level < f64::MIN_POSITIVE / 0.9 {
            0.0
        } else {
            level * 0.9
        };
        let depth = if self.envelope >= std::f64::consts::FRAC_PI_2 {
            scale
        } else {
            self.envelope.sin() * scale
        };
        let sample = self.delayed;
        self.delayed = self.recent;
        self.recent = input;
        (sample, depth.min(MAX_DEPTH as f64))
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
        limit *= 1.618033988749895;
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
        let mut slots = [0; MAX_DEPTH];
        for position in 0..=10_080 {
            for (stage, slot) in slots.iter().enumerate() {
                assert_eq!(*slot, position % (2 * (stage + 1)));
            }
            advance_windows(&mut slots);
        }
    }

    #[test]
    fn steady_input_lets_the_detector_reach_zero() {
        let mut detector = Curvature::default();
        let scale = depth_scale(1., 192_000.);
        for _ in 0..8192 {
            detector.push(0.125, scale);
        }
        assert_eq!(detector.envelope, 0.0);
        assert_eq!(detector.push(0.125, scale), (0.125, 0.0));
        assert!(detector.push(-0.125, scale).1 > 0.0);
    }
}
