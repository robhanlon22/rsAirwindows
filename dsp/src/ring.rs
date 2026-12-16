//! Sine carrier and transfer curve for both RingModulator layouts.
use std::f64::consts::TAU;

#[derive(Debug, Default)]
pub struct Carrier {
    phase: f64,
}

impl Carrier {
    #[inline]
    pub fn process(&mut self, input: f64, increment: f64, soar: f64) -> f64 {
        self.phase += increment;
        if self.phase > TAU {
            self.phase -= TAU;
        }
        modulate(input, self.phase.sin(), soar)
    }
}

#[inline]
fn modulate(input: f64, carrier: f64, soar: f64) -> f64 {
    if input == 0.0 || carrier == 0.0 {
        return 0.0;
    }
    // Add the bias before choosing the denominator, as in the original.
    let bias = soar * soar;
    let (numerator, denominator) = if input.abs() < carrier.abs() + bias {
        (carrier.abs(), input.abs() + bias)
    } else {
        (input.abs(), carrier.abs() + bias)
    };
    let amplitude = (numerator / denominator).sqrt() * denominator;
    if input.is_sign_positive() == carrier.is_sign_positive() {
        (amplitude - soar).max(0.0)
    } else {
        (soar - amplitude).min(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::modulate;
    #[test]
    fn carrier_zero_crossings_and_all_four_quadrants() {
        for soar in [0.0, 0.3] {
            assert_eq!(modulate(0., 0., soar), 0.);
            assert_eq!(modulate(-0.2, 0., soar), 0.);
            assert_eq!(modulate(0., -1., soar), 0.);
            for (x, y) in [(0.5, 0.75), (0.75, 0.5)] {
                let value = modulate(x, y, soar);
                assert!(value > 0.);
                assert_eq!(modulate(-x, -y, soar), value);
                assert_eq!(modulate(x, -y, soar), -value);
                assert_eq!(modulate(-x, y, soar), -value);
            }
        }
    }
}
