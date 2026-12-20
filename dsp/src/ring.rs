//! Sine carrier and transfer curve for both RingModulator layouts.
use crate::noise;
use std::f64::consts::TAU;

/// Convert the carrier's radians per sample at the reference rate to hertz.
pub fn frequency_hz(control: f64) -> f64 {
    control.powf(5.0) * 44_100.0 / TAU
}

#[derive(Debug, Clone, Copy)]
pub struct Mix {
    soar: f64,
    wet: f64,
}

impl Mix {
    pub fn new(soar: f64, mix: f64) -> Self {
        Self {
            soar: 0.3 - soar * 0.3,
            wet: mix.powf(2.),
        }
    }
}

#[derive(Debug, Default)]
pub struct Carrier {
    phase: f64,
    started: bool,
}

impl Carrier {
    #[inline]
    pub fn process(&mut self, input: f64, increment: f64, scale: f64, mix: Mix) -> f64 {
        // The design advances before multiplying the input at time
        // zero. Retain that phase offset even at faster host clocks.
        self.phase += if self.started {
            increment / scale
        } else {
            self.started = true;
            increment
        };
        if self.phase > TAU {
            self.phase -= TAU;
        }
        // Keep time through silence and dry blocks. Feeding the usual
        // denormal noise into the square root makes silence audible.
        let dry = noise::flush_tiny(input);
        if mix.wet == 0. || dry == 0. {
            return dry;
        }
        let output = modulate(dry, self.phase.sin(), mix.soar);
        output * mix.wet + dry * (1. - mix.wet)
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
