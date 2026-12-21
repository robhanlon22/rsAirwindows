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
    #[inline]
    fn apply(self, dry: f64, sine: f64) -> f64 {
        modulate(dry, sine, self.soar) * self.wet + dry * (1. - self.wet)
    }
}

#[derive(Debug, Default)]
pub struct Carrier {
    phase: f64,
    started: bool,
}

impl Carrier {
    #[inline]
    fn advance(&mut self, increment: f64, scale: f64) {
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
    }

    #[inline]
    pub fn process(&mut self, input: f64, increment: f64, scale: f64, mix: Mix) -> f64 {
        self.advance(increment, scale);
        let dry = noise::flush_tiny(input);
        if mix.wet == 0. || dry == 0. {
            return dry;
        }
        mix.apply(dry, self.phase.sin())
    }

    /// All mono lanes driven by the same control stream advance through
    /// one common phase, including silent and dry intervals.
    #[inline]
    pub fn frame<const N: usize>(
        &mut self,
        input: [f64; N],
        increment: f64,
        scale: f64,
        mix: Mix,
    ) -> [f64; N] {
        self.advance(increment, scale);
        // Keep time through silence and dry blocks. Feeding the usual
        // denormal noise into the square root makes silence audible.
        let dry = input.map(noise::flush_tiny);
        if mix.wet == 0. || dry == [0.; N] {
            return dry;
        }
        let sine = self.phase.sin();
        dry.map(|x| if x == 0. { x } else { mix.apply(x, sine) })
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
    use super::{Carrier, Mix, modulate};
    #[test]
    fn a_shared_phase_keeps_advancing_when_only_one_lane_is_audible() {
        let mut shared = Carrier::default();
        let mut individual = [Carrier::default(), Carrier::default()];
        for i in 0..4096 {
            let x = (f64::from(i) * 0.37).sin();
            let input = match (i / 31) % 4 {
                0 => [x, -0.],
                1 => [0., x],
                2 => [-0., 0.],
                _ => [-x, x],
            };
            let mix = Mix::new(0.4, if i % 7 == 0 { 0. } else { 0.69 });
            let output = shared.frame(input, x.abs(), 2.17, mix);
            for ch in 0..2 {
                let expected = individual[ch].process(input[ch], x.abs(), 2.17, mix);
                assert_eq!(output[ch].to_bits(), expected.to_bits());
            }
        }
    }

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
