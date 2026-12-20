//! Derivative compensation for native-rate nonlinear stages.

/// Take first through fourth differences at fixed physical intervals.
/// Interpolate the removed signal once for each lag. Re-interpolating
/// each successive derivative would accumulate error at high frequencies.
#[derive(Debug, Default)]
pub struct TimedCompensation(crate::delay::TapHistory<4, 1, 64>);

impl TimedCompensation {
    /// Match the original processor's update frequency. For alternating
    /// stages, pass half the design rate and call once per host frame.
    pub fn prepare(&mut self, rate: f64, design_rate: f64) {
        self.0.prepare(rate / design_rate);
    }

    /// No change was removed in this frame.
    #[inline]
    pub fn skip(&mut self) {
        self.0.push([0.]);
    }

    #[inline]
    pub fn apply(&mut self, dry: f64, shaped: f64) -> f64 {
        self.correct(dry - shaped, shaped)
    }

    #[inline]
    pub fn correct(&mut self, change: f64, shaped: f64) -> f64 {
        self.0.push([change]);
        let mut lane = [0.; 5];
        lane[0] = change;
        for (slot, [value]) in lane[1..].iter_mut().zip(self.0.frames()) {
            *slot = value;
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
