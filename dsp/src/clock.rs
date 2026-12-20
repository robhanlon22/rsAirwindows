//! Timing controls shared by the three clock processors.
use crate::Menu;

const REFERENCE_HZ: f64 = 44100.;

/// A control oscillator calibrated on design frames. The residual measures
/// the portion of the current design interval still to play. Count Hertz
/// rather than rounded time steps so 147:160 and 147:640 close exactly.
#[derive(Debug, Default)]
pub struct Interval {
    rate: f64,
    remaining: f64,
}

impl Interval {
    /// Oscillators that advance before the first output already
    /// contribute a full design tick at t=0. Count host intervals
    /// only between successive samples.
    #[inline]
    pub fn advance_from_origin(&mut self, rate: f64) -> bool {
        if self.rate == 0. {
            self.rate = rate;
            return true;
        }
        self.advance(rate)
    }

    #[inline]
    pub fn advance(&mut self, rate: f64) -> bool {
        if self.rate != rate {
            if self.rate > 0. {
                self.remaining *= rate / self.rate;
            }
            self.rate = rate;
        }
        self.remaining -= REFERENCE_HZ;
        if self.remaining < 0. {
            self.remaining += rate;
            true
        } else {
            false
        }
    }

    /// Fraction of the latest design interval left after this frame.
    #[inline]
    pub fn remaining(&self) -> f64 {
        self.remaining / self.rate
    }
}

pub fn tempo(x: f64) -> f64 {
    (x * 200.99).trunc() + 40.0
}

pub fn pulses_per_beat(x: f64) -> f64 {
    ((x * 16.99).trunc() / 4.0).max(0.125)
}

pub fn count(x: f64) -> f64 {
    (x * 32.99).trunc()
}

/// Pattern codes with the pulse count when it differs from the code.
/// Code zero produces an unaccented pulse train.
pub const COUNTS: Menu = Menu::with_selector(
    &[
        "0 (Unaccented)",
        "1",
        "2",
        "3",
        "4",
        "5",
        "6",
        "7",
        "8",
        "9",
        "10",
        "11",
        "12 (11 pulses)",
        "13 (11 pulses)",
        "14 (11 pulses)",
        "15 (13 pulses)",
        "16",
        "17 (13 pulses)",
        "18 (13 pulses)",
        "19 (17 pulses)",
        "20 (17 pulses)",
        "21 (17 pulses)",
        "22 (17 pulses)",
        "23 (19 pulses)",
        "24",
        "25 (19 pulses)",
        "26 (19 pulses)",
        "27 (19 pulses)",
        "28 (23 pulses)",
        "29 (23 pulses)",
        "30 (23 pulses)",
        "31 (23 pulses)",
        "32",
    ],
    |x, _| count(x) as usize,
);

pub const BEATS: [i32; COUNTS.labels.len()] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 11, 11, 11, 13, 16, 13, 13, 17, 17, 17, 17, 19, 24, 19,
    19, 19, 23, 23, 23, 23, 32,
];

// Extra accents by count code. Several codes use the same bar length but
// emphasize different subdivisions. Beat numbers start at one.
const ACCENTS: [&[(usize, f64)]; BEATS.len()] = [
    &[],
    &[],
    &[],
    &[],
    &[(3, 0.9)],
    &[(4, 0.9)],
    &[(4, 0.9)],
    &[(5, 0.9)],
    &[(5, 0.9)],
    &[(4, 0.9), (7, 0.8)],
    &[(6, 0.9)],
    &[(4, 0.9), (7, 0.8), (10, 0.7)],
    &[(5, 0.9), (9, 0.8)],
    &[(6, 0.9), (11, 0.8)],
    &[(7, 0.9)],
    &[(4, 0.9), (7, 0.8), (10, 0.7)],
    &[(9, 0.9)],
    &[(5, 0.9), (9, 0.8)],
    &[(6, 0.9), (11, 0.8)],
    &[(5, 0.9), (9, 0.85), (13, 0.8), (17, 0.75)],
    &[(6, 0.9), (11, 0.8), (16, 0.7)],
    &[(8, 0.9), (15, 0.8)],
    &[(9, 0.9), (17, 0.8)],
    &[(5, 0.9), (9, 0.85), (13, 0.8), (17, 0.75)],
    &[(9, 0.9), (17, 0.8)],
    &[(6, 0.9), (11, 0.8), (16, 0.7)],
    &[(8, 0.9), (15, 0.8)],
    &[(9, 0.9), (17, 0.8)],
    &[(5, 0.9), (9, 0.85), (13, 0.8), (17, 0.75), (21, 0.7)],
    &[(6, 0.9), (11, 0.8), (16, 0.7)],
    &[(8, 0.9), (15, 0.8), (22, 0.7)],
    &[(9, 0.9), (17, 0.8)],
    &[(9, 0.9), (17, 0.8), (25, 0.7)],
];

#[derive(Debug, Clone, Copy, Default)]
struct Beat {
    accent: f64,
    offset: f64,
}

#[derive(Debug)]
pub struct Clock {
    interval: Interval,
    previous: f64,
    phase: f64,
    position: f64,
    step: f64,
    increment: f64,
    index: usize,
    beat: Beat,
    pattern: Pattern,
    noise: crate::noise::Stereo,
}

impl Default for Clock {
    fn default() -> Self {
        Self {
            interval: Interval::default(),
            previous: 0.,
            phase: 0.0,
            position: 0.0,
            step: 1.0,
            increment: 0.0,
            index: 0,
            beat: Beat::default(),
            pattern: Pattern::default(),
            noise: Default::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Pattern {
    pub first: f64,
    pub first_offset: f64,
    pub accent_offset: f64,
    pub swing: f64,
    pub swagger: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct Pulse {
    pub accent: f64,
    pub chase: f64,
    pub decay: f64,
    pub width: f64,
}

impl Pulse {
    pub fn new(accent: f32, boost: f32, speed: f32) -> Self {
        let speed = f64::from(speed);
        let chase = speed * 0.00016 + 1.6e-05;
        Self {
            accent: 1.0 - (1.0 - f64::from(accent)).powf(2.0),
            chase,
            decay: 1.0 - chase * (1.0 - speed + 0.5) * 4.0,
            width: (f64::from(boost) * 0.2 - (1.0 - speed) * 0.03) / chase,
        }
    }
}

#[derive(Debug)]
pub struct Timing {
    rate: f64,
    pub bpm: f64,
    pub samples: f64,
    step: f64,
    period: f64,
    code: usize,
    length: usize,
}

impl Timing {
    pub fn new(rate: f64, tempo_control: f32, count: f32, tuple: f32) -> Self {
        let bpm = tempo(f64::from(tempo_control));
        let pulses_per_beat = pulses_per_beat(f64::from(tuple));
        let code = COUNTS.index(count);
        // Advance by BPM times pulses per beat. This is an exact multiple
        // of 1/8 even when the period in samples is fractional.
        let step = bpm * pulses_per_beat;
        let period = REFERENCE_HZ * 60.0;
        Self {
            rate,
            bpm,
            samples: period / step,
            step,
            period,
            code,
            length: BEATS[code] as usize,
        }
    }
}

impl Pattern {
    fn beat(self, t: &Timing, index: usize) -> Beat {
        if index == 1 {
            // Count zero still wraps to beat one. It has no downbeat accent.
            return Beat {
                accent: if t.code == 0 { 0.0 } else { self.first },
                offset: self.first_offset,
            };
        }
        for &(position, accent) in ACCENTS[t.code] {
            if position == index {
                return Beat {
                    accent,
                    offset: self.accent_offset,
                };
            }
        }
        let length = t.length as f64;
        let accent = (length - index as f64 * 2.0).abs() / (length.max(1.0) * 1.618033988749894);
        let offset = if index.is_multiple_of(2) {
            self.swing
        } else {
            self.swagger * (1.0 - accent)
        };
        Beat { accent, offset }
    }
}

impl Clock {
    pub fn pattern(&mut self, t: &Timing, p: Pattern) {
        // Retuning preserves the elapsed time in samples.
        if self.step != t.step {
            self.position = (self.position / self.step) * t.step;
            self.step = t.step;
        }
        self.pattern = p;
        // If Count shrinks mid-bar, finish the old beat with its existing accent and offset.
        if self.index <= t.length || self.index == 1 {
            self.beat = p.beat(t, self.index);
        }
    }

    // Keep pattern lookup out of the sample loop between beats.
    #[cold]
    fn next_beat(&mut self, t: &Timing) {
        self.position -= t.period;
        // A shorter period can put the cursor beyond the next beat.
        // Advance once on that edit and start the new beat here.
        if self.position >= t.step {
            self.position = 0.0;
        }
        self.index += 1;
        if self.index > t.length {
            self.index = 1;
        }
        self.beat = self.pattern.beat(t, self.index);
    }

    fn tick(&mut self, t: &Timing, p: &Pulse) -> f64 {
        // Advance the envelope exactly once per design frame. Synthesize
        // the sine at every host instant, including between these steps.
        if self.interval.advance_from_origin(t.rate) {
            self.previous = self.increment;
            self.position += t.step;
            if self.position >= t.period {
                self.next_beat(t);
            }
            let beat = self.beat;
            if self.position < (p.width + beat.offset) * t.step
                && self.position > beat.offset * t.step
            {
                self.increment = (beat.accent * p.accent + (1.0 - p.accent)) * p.chase
                    + self.increment * (1.0 - p.chase);
            } else {
                self.increment *= p.decay;
            }
            // A silent pulse can keep decaying inside either branch. Stop
            // before the oscillator product can enter the subnormal range.
            if self.increment < f64::MIN_POSITIVE.sqrt() {
                self.increment = 0.0;
            }
            self.phase += self.increment;
            if self.phase > std::f64::consts::TAU {
                self.phase -= std::f64::consts::TAU;
            }
        }
        let left = self.interval.remaining();
        let phase = self.phase - self.increment * left;
        let amplitude = self.increment + (self.previous - self.increment) * left;
        phase.sin() * amplitude
    }

    pub fn render(
        &mut self,
        t: &Timing,
        pulse: Pulse,
        precision: crate::Precision,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let sample = (self.tick(t, &pulse) * 8.0).sin();
            [*l, *r] = self.noise.output([sample; 2], precision);
        }
    }

    pub fn render_triplet(
        &mut self,
        t: &Timing,
        pulse: Pulse,
        precision: crate::Precision,
        left: &mut [f64],
        right: &mut [f64],
    ) {
        for (l, r) in left.iter_mut().zip(right) {
            let sample = (self.tick(t, &pulse) * 5.0).sin();
            [*l, *r] = self.noise.output_decorrelated([sample; 2], precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Clock, Pattern, Pulse, Timing};

    #[test]
    fn a_tempo_change_keeps_elapsed_samples_and_wraps_at_most_once() {
        let mut clock = Clock::default();
        let slow = Timing::new(44_100., 0., 0.5, 0.25);
        let fast = Timing::new(44_100., 1., 0.5, 0.25);
        let pattern = Pattern {
            first: 1.,
            first_offset: 0.,
            accent_offset: 0.,
            swing: 0.,
            swagger: 0.,
        };
        let pulse = Pulse::new(1., 1., 1.);
        clock.pattern(&slow, pattern);
        clock.position = 8_000. * slow.step;
        clock.pattern(&fast, pattern);
        assert_eq!(clock.position, 8_000. * fast.step);
        clock.pattern(&slow, pattern);
        clock.position = 50_000. * slow.step;
        clock.pattern(&fast, pattern);
        clock.tick(&fast, &pulse);
        assert_eq!((clock.index, clock.position), (1, 0.));
    }

    #[test]
    fn shortening_a_pattern_finishes_the_current_beat() {
        let pattern = Pattern {
            first: 1.,
            swing: 1.,
            accent_offset: 2.,
            ..Default::default()
        };
        let mut clock = Clock {
            index: 3,
            ..Default::default()
        };
        let four = Timing::new(44_100., 0.4, 0.125, 0.25);
        clock.pattern(&four, pattern);
        assert_eq!(clock.beat.offset, 2.);
        let two = Timing::new(44_100., 0.4, 0.0625, 0.25);
        clock.pattern(&two, pattern);
        assert_eq!(clock.beat.offset, 2.);
        clock.position = two.period - two.step;
        clock.tick(&two, &Pulse::new(1., 1., 1.));
        assert_eq!((clock.index, clock.beat.offset), (1, 0.));
    }

    #[test]
    fn silent_pulses_reduce_the_phase_increment_to_zero_without_subnormals() {
        let timing = Timing::new(44_100., 1., 0., 1.);
        for boost in [0., 1.] {
            let mut clock = Clock::default();
            clock.pattern(
                &timing,
                Pattern {
                    first: 1.,
                    first_offset: 0.,
                    accent_offset: 0.,
                    swing: 0.,
                    swagger: 0.,
                },
            );
            let initial_pulse = Pulse::new(0., 1., 0.75);
            assert!(clock.tick(&timing, &initial_pulse) > 0.);
            let silent = Pulse::new(1., boost, 0.75);
            for _ in 0..2_500_000 {
                let sample = clock.tick(&timing, &silent);
                assert!(!sample.is_subnormal() && !clock.increment.is_subnormal());
                if clock.increment == 0. {
                    break;
                }
            }
            assert_eq!(clock.increment, 0.);
            assert!(clock.phase > 0.);
        }
    }
}
