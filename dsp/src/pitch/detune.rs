//! The eight moving read heads used by StereoDoubler and Doublelay.
use crate::delay::{History, modulation::curved_tap};

const WIDTH: usize = 2300;
const WINDOW: usize = 1100;
const HEADS: usize = 8;

pub fn speeds(detune: f32) -> [f64; 2] {
    let amount = f64::from(detune) * 2.0 - 1.0;
    let trim = amount * amount.abs() / 40.0;
    [1.0 + trim, 1.0 - trim]
}

#[derive(Debug, Default)]
enum Transition {
    #[default]
    Idle,
    Searching {
        frames: usize,
        scores: [Option<f64>; HEADS],
    },
    Fading {
        frames: usize,
        next: usize,
    },
}

#[derive(Debug, Default)]
struct Splice {
    active: usize,
    transition: Transition,
}

// Position zero is the startup position. The running loop includes WIDTH.
fn wrap(position: f64) -> f64 {
    if position > WIDTH as f64 {
        position - WIDTH as f64
    } else {
        position
    }
}

impl Splice {
    fn arm(&mut self, write: usize, read: &[f64; HEADS], speed: f64) {
        if !matches!(self.transition, Transition::Idle) || speed == 1.0 {
            return;
        }
        let position = read[self.active];
        let direction = if speed > 1.0 { 1.0 } else { -1.0 };
        let distance = |to: f64| {
            let d = direction * (position - to);
            if d < 0.0 { d + WIDTH as f64 } else { d }
        };
        let travelled = distance(write as f64);
        let trigger = (WIDTH - WINDOW) as f64;
        if travelled < trigger && travelled + (speed - 1.0).abs() >= trigger {
            // Look back along the path just travelled. A head beyond the
            // trigger would run into the writer before it could splice.
            let scores = read.map(|head| {
                let delta = distance(head);
                (delta > 0.0 && delta <= WINDOW as f64).then_some(0.0)
            });
            self.transition = Transition::Searching { frames: 0, scores };
        }
    }

    // Even a perfect match took at least two windows in the original
    // search. Spend the first measuring similarity and the second moving to
    // the winning head. A change of leader can no longer cut a fade in half.
    fn mix(&mut self, current: f64, sample: impl Fn(usize) -> f64) -> f64 {
        match &mut self.transition {
            Transition::Idle => current,
            Transition::Searching { frames, scores } => {
                for (i, score) in scores.iter_mut().enumerate() {
                    if let Some(score) = score {
                        *score += (0.5 - (current - sample(i)).abs()).max(0.0);
                    }
                }
                *frames += 1;
                if *frames == WINDOW {
                    let mut next = self.active;
                    let mut best = -1.0;
                    for (index, score) in scores.iter().enumerate() {
                        if let Some(value) = *score
                            && value > best
                        {
                            next = index;
                            best = value;
                        }
                    }
                    self.transition = Transition::Fading { frames: 0, next };
                }
                current
            }
            Transition::Fading { frames, next } => {
                *frames += 1;
                let t = *frames as f64 / WINDOW as f64;
                let gain = t * t * (3.0 - 2.0 * t);
                let output = current * (1.0 - gain) + sample(*next) * gain;
                if *frames == WINDOW {
                    self.active = *next;
                    self.transition = Transition::Idle;
                }
                output
            }
        }
    }
}

#[derive(Debug)]
struct Cursors {
    write: usize,
    read: [f64; HEADS],
    splice: Splice,
    previous_lap: Option<f64>,
}

impl Default for Cursors {
    fn default() -> Self {
        // Divide before multiplying. The original thirds are integer offsets.
        let third = (WIDTH / 3) as f64;
        let fifth = (WIDTH / 5) as f64;
        Self {
            write: 0,
            read: [
                0.0,
                third,
                third * 2.0,
                fifth,
                fifth * 2.0,
                fifth * 3.0,
                fifth * 4.0,
                (WIDTH / 2) as f64,
            ],
            splice: Splice::default(),
            previous_lap: None,
        }
    }
}

// A read head can gain or lose at most 1/40 of a sample per frame.
// A 32-frame fade fits within one position on either side of the writer.
const FADE_STEP: f64 = 1.0 / 32.0;
type Samples = History<f64, { WIDTH + 2 }>;

fn tap(history: &Samples, write: usize, position: f64, previous_lap: &mut Option<f64>) -> f64 {
    // Positions just below 1 share their first slot with WIDTH.
    let base = position as usize;
    let age = (write + WIDTH - base) % WIDTH;
    let fraction = position - base as f64;
    let read = |age: usize| {
        let samples = [age, age - 1, age - 2].map(|i| history.at(i));
        curved_tap(fraction, samples) * 0.5
    };
    if age >= 2 {
        *previous_lap = None;
        return read(age);
    }

    // A triplet at the writer would combine this pass and the last.
    // Only crossfade when an already running head changes sides.
    let target = f64::from(age == 0 && fraction != 0.0);
    let mix = previous_lap.get_or_insert(target);
    *mix += (target - *mix).clamp(-FADE_STEP, FADE_STEP);
    if *mix == 1.0 {
        return read(WIDTH + age);
    }
    let recent = curved_tap(0.0, [0, 1, 2].map(|i| history.at(i))) * 0.5;
    if *mix == 0.0 {
        return recent;
    }
    recent * (1.0 - *mix) + read(WIDTH + age) * *mix
}

#[derive(Debug, Default)]
pub struct Voice {
    history: Samples,
    cursors: Cursors,
}

impl Voice {
    pub fn reset(&mut self) {
        self.history.reset();
        self.cursors = Cursors::default();
    }

    pub fn process(&mut self, input: f64, speed: f64) -> f64 {
        let Cursors {
            write,
            read,
            splice,
            previous_lap,
        } = &mut self.cursors;
        splice.arm(*write, read, speed);
        *write = *write % WIDTH + 1;
        self.history.push(input);
        for head in &mut *read {
            *head = wrap(*head + speed);
        }
        let current = tap(&self.history, *write, read[splice.active], previous_lap);
        // Candidate heads are always clear of the writer throughout a splice.
        splice.mix(current, |i| tap(&self.history, *write, read[i], &mut None))
    }
}

#[cfg(test)]
mod tests {
    use super::{Voice, WIDTH};

    #[test]
    fn unity_speed_never_replays_an_impulse_on_the_next_lap() {
        let mut voice = Voice::default();
        let storage = voice.history.as_slices().0.as_ptr();
        for _ in 0..2 {
            assert_eq!(voice.process(1.0, 1.0), 0.49);
            assert_eq!(voice.process(0.0, 1.0), 0.52);
            assert_eq!(voice.process(0.0, 1.0), -0.01);
            for _ in 3..2 * WIDTH {
                assert_eq!(voice.process(0.0, 1.0), 0.0);
            }
            voice.reset();
            assert_eq!(storage, voice.history.as_slices().0.as_ptr());
        }
    }

    #[test]
    fn every_fractional_head_preserves_a_constant_across_wrap() {
        for speed in [0.975, 0.999, 1.0, 1.001, 1.025] {
            let mut voice = Voice::default();
            for _ in 0..=WIDTH {
                voice.process(0.25, speed);
            }
            for _ in 0..WIDTH * 50 {
                let sample = voice.process(0.25, speed);
                assert!((sample - 0.25).abs() < 1e-14, "{speed}: {sample}");
            }
        }
    }

    #[test]
    fn crossing_the_writer_fades_in_time_even_if_the_head_stops() {
        let mut history = super::Samples::default();
        for _ in 0..WIDTH {
            history.push(1.0);
        }
        for _ in 0..3 {
            history.push(-1.0);
        }
        for write in [1, 11, WIDTH] {
            let mut mix = None;
            let mut sample = |position| super::tap(&history, write, position, &mut mix);
            assert_eq!(sample(write as f64), -1.0);
            let position = super::wrap(write as f64 + 0.001);
            for i in 1..=32 {
                let expected = f64::from(i) / 16.0 - 1.0;
                assert_eq!(sample(position), expected);
            }
            let position = write as f64 - 0.001;
            for i in 1..=32 {
                let expected = 1.0 - f64::from(i) / 16.0;
                assert_eq!(sample(position), expected);
            }
        }
    }

    #[test]
    fn first_and_later_splices_keep_the_tone_continuous() {
        for speed in [0.975, 1.025] {
            let mut voice = Voice::default();
            let mut previous = 0.0;
            let mut switches = 0;
            for i in 0..200_000 {
                let active = voice.cursors.splice.active;
                let input = (f64::from(i) * std::f64::consts::TAU * 0.004).sin() * 0.25;
                let output = voice.process(input, speed);
                if active != voice.cursors.splice.active {
                    switches += 1;
                }
                if i >= WIDTH as i32 {
                    assert!((output - previous).abs() < 0.008, "{speed} at {i}");
                }
                previous = output;
            }
            assert!(switches >= 2);
        }
    }

    #[test]
    fn sustained_detune_switches_heads() {
        let mut voice = Voice::default();
        for _ in 0..(WIDTH * 30) {
            voice.process(0.0, 1.025);
        }
        assert_ne!(voice.cursors.splice.active, 0);
    }
}
