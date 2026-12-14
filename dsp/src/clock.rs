//! Timing controls shared by the three clock processors.
use crate::Menu;

pub(crate) fn tempo(x: f64) -> f64 {
    (x * 200.99).trunc() + 40.0
}

pub(crate) fn subdivision(x: f64) -> f64 {
    (x * 16.99).trunc()
}

pub(crate) fn count(x: f64) -> f64 {
    (x * 32.99).trunc()
}

// The original clock shows just the code. Later versions display the
// actual pattern length alongside it when several codes share a length.
pub(crate) const COUNTS: Menu = Menu::with_selector(
    &[
        "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12 (11)", "13 (11)",
        "14 (11)", "15 (13)", "16", "17 (13)", "18 (13)", "19 (17)", "20 (17)", "21 (17)",
        "22 (17)", "23 (19)", "24", "25 (19)", "26 (19)", "27 (19)", "28 (23)", "29 (23)",
        "30 (23)", "31 (23)", "32",
    ],
    |x, _| count(x) as usize,
);

pub(crate) const BEATS: [i32; COUNTS.labels.len()] = [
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

#[derive(Clone, Copy, Default)]
struct Beat {
    accent: f64,
    offset: f64,
}

pub(crate) struct Clock {
    phase: f64,
    position: f64,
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
            increment: 0.0,
            index: 0,
            beats: [Beat::default(); 33],
            noise: Default::default(),
        }
    }
}

pub(crate) struct Pattern {
    pub(crate) first: f64,
    pub(crate) first_offset: f64,
    pub(crate) accent_offset: f64,
    pub(crate) swing: f64,
    pub(crate) swagger: f64,
}
pub(crate) struct Pulse {
    pub(crate) accent: f64,
    pub(crate) chase: f64,
    pub(crate) decay: f64,
    pub(crate) width: f64,
}

impl Pulse {
    pub(crate) fn new(rate: f64, accent: f32, boost: f32, speed: f32) -> Self {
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

pub(crate) struct Timing {
    pub(crate) bpm: f64,
    pub(crate) samples: f64,
    code: usize,
    length: usize,
}
impl Timing {
    pub(crate) fn new(rate: f64, tempo_control: f32, count: f32, tuple: f32) -> Self {
        let bpm = tempo(f64::from(tempo_control));
        let notes = (subdivision(f64::from(tuple)) / 4.0).max(0.125);
        let code = COUNTS.index(count);
        Self {
            bpm,
            samples: rate * 60.0 / (bpm * notes),
            code,
            length: BEATS[code] as usize,
        }
    }
}

impl Clock {
    pub(crate) fn pattern(&mut self, t: &Timing, p: Pattern) {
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
        if t.code > 0 {
            self.beats[1].accent = p.first;
        }
        self.beats[1].offset = p.first_offset;
        for &(index, accent) in ACCENTS[t.code] {
            self.beats[index] = Beat {
                accent,
                offset: p.accent_offset,
            };
        }
    }
    fn tick(&mut self, t: &Timing, p: &Pulse) -> f64 {
        self.position += 1.0;
        if self.position > t.samples {
            self.position = 0.0;
            self.index += 1;
            if self.index > t.length {
                self.index = 1;
            }
        }
        let beat = self.beats[self.index];
        if self.position < p.width + beat.offset && self.position > beat.offset {
            self.increment = (beat.accent * p.accent + (1.0 - p.accent)) * p.chase
                + self.increment * (1.0 - p.chase);
        } else {
            self.increment *= p.decay;
        }
        self.phase += self.increment;
        if self.phase > std::f64::consts::TAU {
            self.phase -= std::f64::consts::TAU;
        }
        self.phase.sin() * self.increment
    }
    pub(crate) fn render(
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
    pub(crate) fn render_triplet(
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
