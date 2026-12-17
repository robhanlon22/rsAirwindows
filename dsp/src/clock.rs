//! Timing controls shared by the three clock processors.
use crate::Menu;

pub fn tempo(x: f64) -> f64 {
    (x * 200.99).trunc() + 40.0
}

pub fn subdivision(x: f64) -> f64 {
    (x * 16.99).trunc()
}

pub fn count(x: f64) -> f64 {
    (x * 32.99).trunc()
}

// The original clock shows just the code. Later versions display the
// actual pattern length alongside it when several codes share a length.
pub const COUNTS: Menu = Menu::with_selector(
    &[
        "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12 (11)", "13 (11)",
        "14 (11)", "15 (13)", "16", "17 (13)", "18 (13)", "19 (17)", "20 (17)", "21 (17)",
        "22 (17)", "23 (19)", "24", "25 (19)", "26 (19)", "27 (19)", "28 (23)", "29 (23)",
        "30 (23)", "31 (23)", "32",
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
    phase: f64,
    position: f64,
    step: f64,
    increment: f64,
    index: usize,
    beats: [Beat; 33],
    noise: crate::noise::Stereo,
}
impl Default for Clock {
    fn default() -> Self {
        Self {
            phase: 0.0,
            position: 0.0,
            step: 1.0,
            increment: 0.0,
            index: 0,
            beats: [Beat::default(); 33],
            noise: Default::default(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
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
    pub fn new(rate: f64, accent: f32, boost: f32, speed: f32) -> Self {
        let speed = f64::from(speed);
        let chase = (speed * 0.00016 + 1.6e-05) / crate::math::scale(rate);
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
        let notes = (subdivision(f64::from(tuple)) / 4.0).max(0.125);
        let code = COUNTS.index(count);
        // Keep the clock in units of BPM times notes per beat. Both are
        // exact multiples of an eighth, even for a seven-way division.
        let step = bpm * notes;
        let period = rate * 60.0;
        Self {
            bpm,
            samples: period / step,
            step,
            period,
            code,
            length: BEATS[code] as usize,
        }
    }
}

impl Clock {
    pub fn pattern(&mut self, t: &Timing, p: Pattern) {
        // Retuning preserves the elapsed time in samples.
        if self.step != t.step {
            self.position = (self.position / self.step) * t.step;
            self.step = t.step;
        }
        let length = t.length as f64;
        // When the count changes mid-bar, leave the active beat in the old tail intact.
        for (i, beat) in self.beats[..=t.length].iter_mut().enumerate() {
            beat.accent = (length - i as f64 * 2.0).abs() / (length.max(1.0) * 1.618033988749894);
            beat.offset = if i % 2 == 0 {
                p.swing
            } else {
                p.swagger * (1.0 - beat.accent)
            };
        }
        // Count zero still wraps to beat one. It has no downbeat accent.
        self.beats[1].accent = if t.code == 0 { 0.0 } else { p.first };
        self.beats[1].offset = p.first_offset;
        for &(index, accent) in ACCENTS[t.code] {
            self.beats[index] = Beat {
                accent,
                offset: p.accent_offset,
            };
        }
    }
    fn tick(&mut self, t: &Timing, p: &Pulse) -> f64 {
        self.position += t.step;
        if self.position >= t.period {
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
        }
        let beat = self.beats[self.index];
        if self.position < (p.width + beat.offset) * t.step && self.position > beat.offset * t.step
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
        self.phase.sin() * self.increment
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
        let pulse = Pulse::new(44_100., 1., 1., 1.);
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
    fn silent_pulses_come_to_rest_in_both_envelope_branches() {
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
            let strike = Pulse::new(44_100., 0., 1., 0.75);
            assert!(clock.tick(&timing, &strike) > 0.);
            let silent = Pulse::new(44_100., 1., boost, 0.75);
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
