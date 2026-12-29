//! ElectroHat · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<State, 5, 0b11100>;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Pattern {
    moduli: [i32; 6],
    period: i32,
    electro: bool,
    preset_brightness: Option<f64>,
}

impl Pattern {
    fn new(mode: f32, trim: f32) -> Self {
        let (voice, trim, preset_brightness) = match MODES.index(mode) {
            3 => (1, 0.411, Some(0.87)),
            4 => (2, 0.111, Some(1.0)),
            5 => (2, 0.299, Some(0.359)),
            index => (index + 1, f64::from(trim), None),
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
            preset_brightness,
        }
    }
}

#[derive(Debug, Clone)]
struct Clock {
    tick: i32,
    previous: i32,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            tick: noise::sequence_start(3746926),
            previous: 0,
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
}

#[derive(Debug, Default, Clone)]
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

#[derive(Debug, Default, Clone)]
struct Voice {
    clock: Clock,
    channels: [Channel; 2],
    hold: bool,
}

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    pattern: airwindows_dsp::ramp::Crossfade<Pattern>,
    voices: [Voice; 2],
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
        let pattern = Pattern::new(mode, trim);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = [*l, *r];
            // Trim changes integer moduli. Interpolating it directly
            // would play a succession of unrelated patterns.
            let frame =
                self.pattern
                    .render_with(pattern, sample_rate, &mut self.voices, |p, voice| {
                        // Above 64 kHz alternate an excitation with a held
                        // unfiltered pulse. The final sum runs every frame.
                        let pulse = (!voice.hold).then(|| voice.clock.advance(&p));
                        voice.hold = sample_rate > 64_000. && !voice.hold;
                        let bright = p.preset_brightness.unwrap_or(f64::from(brightness));
                        std::array::from_fn(|ch| {
                            let channel = &mut voice.channels[ch];
                            let excited = if let Some((pulse, reverse)) = pulse {
                                let driven = dry[ch].abs() * f64::from(output);
                                channel.excite(driven, pulse, reverse, bright)
                            } else {
                                channel.unfiltered
                            };
                            channel.smooth(excited)
                        })
                    });
            [*l, *r] = self
                .noise
                .output(math::mix(dry, frame, f64::from(wet)), precision);
        }
    }
}

#[test]
fn every_pattern_has_a_valid_signed_clock_period() {
    // Each modulus is monotone in positive f32 Trim. Visit the first
    // float of every distinct tuple, including the fixed presets.
    let mut clock = Clock::default();
    for mode in [0., 0.2, 0.4, 0.6, 0.8, 1.] {
        let end = 1_f32.to_bits() + 1;
        let mut bits = 0;
        while bits < end {
            let pattern = Pattern::new(mode, f32::from_bits(bits));
            assert!(!matches!(pattern.period, 0 | -1), "{pattern:?}");
            assert!(pattern.moduli.iter().all(|&m| m >= 2));
            clock.advance(&pattern);
            let mut hi = end;
            bits += 1;
            while bits < hi {
                let mid = bits + (hi - bits) / 2;
                if Pattern::new(mode, f32::from_bits(mid)) == pattern {
                    bits = mid + 1;
                } else {
                    hi = mid;
                }
            }
        }
    }
}
