//! ElectroHat · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Menu, Parameter, Precision, math, noise};

const MODES: Menu = Menu::new(&["Syn Hat", "Electro", "Dense", "606 St", "808 St", "909 St"]);

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ElectroHat",
    "rselec",
    &[
        Parameter::new("HiHat", 0.0).menu(MODES),
        Parameter::new("Trim", 0.5),
        Parameter::new("Bright", 1.0),
        Parameter::new("Output", 0.1),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug)]
struct Pattern {
    moduli: [i32; 6],
    period: i32,
    electro: bool,
    brighten: f64,
}

impl Pattern {
    fn new(mode: f32, trim: f32, brightness: f32) -> Self {
        let (voice, trim, brighten) = match MODES.index(mode) {
            3 => (1, 0.411, 0.87),
            4 => (2, 0.111, 1.0),
            5 => (2, 0.299, 0.359),
            index => (index + 1, f64::from(trim), f64::from(brightness)),
        };
        let increment = trim * 0.98 + 0.01 + (voice + 1) as f64;
        let mut power = 1.0;
        let moduli = std::array::from_fn(|_| {
            power *= increment;
            power as i32
        });
        // Keep the signed 32-bit product. Its wrap is part of the pattern.
        let period = moduli[1..].iter().rev().copied().fold(1, i32::wrapping_mul);
        Self {
            moduli,
            period,
            electro: voice == 2,
            brighten,
        }
    }
}

#[derive(Debug)]
struct Clock {
    tick: i32,
    previous: i32,
    active: bool,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            tick: 3746926,
            previous: 0,
            active: true,
        }
    }
}

impl Clock {
    fn advance(&mut self, pattern: &Pattern) -> (f64, bool) {
        self.tick = self.tick.wrapping_add(1) % pattern.period;
        let mut pulse = self.tick;
        for modulus in pattern.moduli.iter().rev() {
            pulse = pulse.wrapping_mul(pulse) % modulus;
        }
        let difference = (self.previous - pulse).abs();
        let sum = (self.previous + pulse).abs();
        self.previous = pulse;
        let reverse = if pattern.electro {
            difference > sum
        } else {
            difference < sum
        };
        (f64::from(pulse), reverse)
    }

    fn generate(&mut self, half_rate: bool) -> bool {
        let active = self.active;
        self.active = !half_rate || !active;
        active
    }
}

#[derive(Debug, Default)]
struct Channel {
    unfiltered: f64,
    previous: f64,
}

impl Channel {
    fn excite(&mut self, input: f64, pulse: f64, reverse: bool, brightness: f64) -> f64 {
        let mut x = input * pulse;
        if reverse {
            x *= -pulse;
        }
        let previous = std::mem::replace(&mut self.unfiltered, x);
        x - previous * brightness
    }

    fn smooth(&mut self, x: f64) -> f64 {
        x + std::mem::replace(&mut self.previous, x)
    }
}

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    clock: Clock,
    channels: [Channel; 2],
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [mode, trim, brightness, output, wet] = *params;
        let pattern = Pattern::new(mode, trim, brightness);
        let half_rate = sample_rate as f32 > 64000.0;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = [*l, *r];
            let frame = if self.clock.generate(half_rate) {
                let (pulse, reverse) = self.clock.advance(&pattern);
                std::array::from_fn(|ch| {
                    let driven = dry[ch].abs() * f64::from(output);
                    let excited =
                        self.channels[ch].excite(driven, pulse, reverse, pattern.brighten);
                    self.channels[ch].smooth(excited)
                })
            } else {
                // Held frames use the raw pulse before brightness filtering.
                std::array::from_fn(|ch| self.channels[ch].smooth(self.channels[ch].unfiltered))
            };
            [*l, *r] = self
                .noise
                .output(math::mix(dry, frame, f64::from(wet)), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn switching_to_full_rate_finishes_the_pending_hold() {
        let mut clock = Clock::default();
        assert!(clock.generate(true));
        assert!(!clock.generate(false));
        assert!(clock.generate(false));
    }
}
