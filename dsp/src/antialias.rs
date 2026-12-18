//! Midpoint interpolation and alternating distortion residuals.
//! Density2 and Slew2 switch banks every half-step. MultiBandDistortion keeps
//! the same bank for both evaluations and switches once per stereo frame.
#[derive(Debug, Default)]
pub struct Residual {
    previous: [f64; 3],
    difference: f64,
}

const DECAY: f64 = 0.915965594177219;

impl Residual {
    /// Advance both phases when the midpoint itself has zero error.
    pub fn full_step(&mut self, delta: f64) -> [f64; 2] {
        // The stored magnitude is zero or at least four times the
        // smallest normal value. Both multiplications stay in range.
        let half = self.difference * DECAY * DECAY;
        let full = normal(delta - half);
        self.difference = -full;
        [half, full * DECAY]
    }

    pub fn midpoint(&mut self, x: f64) -> f64 {
        let [a, b, c] = self.previous;
        self.previous = [x, a, b];
        (x + a + (-b + c) * 0.041421356237309505) / 2.0
    }

    pub fn push(&mut self, delta: f64, bank: usize) -> f64 {
        // One bank receives exactly the opposite correction of the other.
        // Store bank zero and recover the sign when reading bank one.
        let previous = if bank == 0 {
            self.difference
        } else {
            -self.difference
        };
        let current = normal(previous * DECAY + delta);
        self.difference = if bank == 0 { current } else { -current };
        current * DECAY
    }
}

fn normal(value: f64) -> f64 {
    if value.abs() < 4. * f64::MIN_POSITIVE {
        0.
    } else {
        value
    }
}

#[cfg(test)]
mod tests {
    use super::Residual;

    #[test]
    fn zero_midpoint_error_matches_two_phase_updates() {
        let mut pair = Residual::default();
        let mut steps = Residual::default();
        for delta in [0.125, -0.25, 0.75, 0., -1.].into_iter().cycle().take(512) {
            assert_eq!(
                pair.full_step(delta),
                [steps.push(0., 0), steps.push(delta, 1)]
            );
        }
        for _ in 0..8192 {
            for sample in pair.full_step(0.) {
                assert!(!sample.is_subnormal());
            }
        }
        assert_eq!(pair.difference, 0.);
    }

    #[test]
    fn both_phase_orders_match_the_two_accumulators() {
        const DECAY: f64 = 0.915965594177219;
        for order in [[0, 1, 0, 1], [1, 0, 1, 0], [0, 0, 1, 1]] {
            let mut residual = Residual::default();
            let mut banks = [0.; 2];
            for (delta, bank) in [0.375, -0.25, -0.125, 0.5].into_iter().zip(order) {
                banks[bank] = banks[bank] * DECAY + delta;
                banks[1 - bank] = banks[1 - bank] * DECAY - delta;
                assert_eq!(residual.push(delta, bank), banks[bank] * DECAY);
            }
        }
    }

    #[test]
    fn a_single_correction_decays_to_zero_without_subnormal_returns() {
        let mut residual = Residual::default();
        residual.push(0.25, 1);
        for i in 0..8192 {
            let correction = residual.push(0., i % 2);
            assert!(!(correction * 0.5).is_subnormal());
        }
        assert_eq!(residual.difference, 0.);
    }
}
