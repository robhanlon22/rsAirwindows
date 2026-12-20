//! Derivative compensation for native-rate nonlinear stages.

/// Take first through fourth differences at fixed physical intervals.
/// Interpolate the removed signal once for each lag. Re-interpolating
/// each successive derivative would accumulate error at high frequencies.
#[derive(Debug)]
pub struct TimedCompensation {
    // Four taps each up to 192000 / 22050 frames back plus
    // three neighbours. Use an inline power-of-two ring.
    values: [f64; 64],
    head: usize,
    ages: [crate::delay::AudioTap; 4],
    tuning: (f64, f64),
}
impl Default for TimedCompensation {
    fn default() -> Self {
        Self {
            values: [0.; 64],
            head: 0,
            ages: Default::default(),
            tuning: (0., 0.),
        }
    }
}

impl TimedCompensation {
    /// Match the original processor's update frequency. For alternating
    /// stages, pass half the design rate and call once per host frame.
    pub fn prepare(&mut self, rate: f64, design_rate: f64) {
        if self.tuning != (rate, design_rate) {
            let grid = crate::delay::AudioGrid::with_scale(rate, rate / design_rate);
            self.ages = [1, 2, 3, 4].map(|i| grid.tap(i));
            self.tuning = (rate, design_rate);
        }
    }

    #[inline]
    fn push(&mut self, x: f64) {
        self.head = (self.head + 63) % 64;
        self.values[self.head] = x;
    }

    /// No change was removed in this frame.
    #[inline]
    pub fn skip(&mut self) {
        self.push(0.);
    }

    #[inline]
    pub fn apply(&mut self, dry: f64, shaped: f64) -> f64 {
        self.correct(dry - shaped, shaped)
    }

    #[inline]
    pub fn correct(&mut self, change: f64, shaped: f64) -> f64 {
        self.push(change);
        let mut lane = [0.; 5];
        lane[0] = change;
        for (slot, tap) in lane[1..].iter_mut().zip(&self.ages) {
            *slot = tap.read(|k| self.values[(self.head + k) % 64]);
        }
        let mut dx = [0.; 4];
        for (order, out) in dx.iter_mut().enumerate() {
            for k in 0..4 - order {
                lane[k] = lane[k + 1] - lane[k];
            }
            *out = lane[0];
        }
        shaped * (1. + dx[1].abs() * 0.0618 + dx[2].abs() * -0.05982 + dx[3].abs() * 0.0206)
    }
}

#[cfg(test)]
mod tests {
    use super::{super::Compensation, TimedCompensation};

    #[test]
    fn integer_phases_reproduce_the_original_derivatives() {
        for n in 1..=8 {
            let mut original: [Compensation; 8] = Default::default();
            let mut physical = TimedCompensation::default();
            physical.prepare(22_050. * n as f64, 22_050.);
            for i in 0..512 {
                let x = (i as f64 * 0.47).sin();
                let y = x.sin();
                assert_eq!(original[i % n].apply(x, y), physical.apply(x, y));
            }
        }
    }
}
