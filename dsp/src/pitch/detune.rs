//! The eight moving read heads used by StereoDoubler and Doublelay.
use crate::delay::{DelayGrid, PreparedHistory, TapBank, modulation::curved_tap};

const WIDTH: usize = 2300;
const WINDOW: usize = 1100;
const HEADS: usize = 8;

/// Keep the original head spacing in design samples and sample
/// history on the native timeline. Only the relative head speed,
/// search duration and crossfade step depend on the host rate.
#[derive(Debug)]
pub struct Timing {
    pub grid: DelayGrid,
    pub emphasis: crate::delay::emphasis::Tuning,
    scale: f64,
    window: usize,
}

impl Default for Timing {
    fn default() -> Self {
        Self::new(crate::delay::ALIGNMENT_HZ)
    }
}

impl Timing {
    pub fn retune(&mut self, rate: f64) -> &Self {
        if self.grid.rate() != rate {
            *self = Self::new(rate);
        }
        self
    }

    pub fn new(rate: f64) -> Self {
        let scale = crate::math::scale(rate);
        Self {
            grid: DelayGrid::new(rate),
            emphasis: crate::delay::emphasis::Tuning::new(rate),
            scale,
            window: (WINDOW as f64 * scale).round() as usize,
        }
    }
}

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
fn wrap(position: f64, width: usize) -> f64 {
    if position > width as f64 {
        position - width as f64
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
    fn mix(&mut self, current: f64, window: usize, sample: impl Fn(usize) -> f64) -> f64 {
        match &mut self.transition {
            Transition::Idle => current,
            Transition::Searching { frames, scores } => {
                for (i, score) in scores.iter_mut().enumerate() {
                    if let Some(score) = score {
                        *score += (0.5 - (current - sample(i)).abs()).max(0.0);
                    }
                }
                *frames += 1;
                if *frames >= window {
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
                // Retain the live cursor if the rate changes during a splice.
                let t = (*frames).min(window) as f64 / window as f64;
                let gain = t * t * (3.0 - 2.0 * t);
                let output = current * (1.0 - gain) + sample(*next) * gain;
                if *frames >= window {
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
    travel: f64,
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
            travel: 0.,
        }
    }
}

// A read head can gain or lose at most 1/40 of a sample per frame.
// A 32-frame fade fits within one position on either side of the writer.
const FADE_STEP: f64 = 1.0 / 32.0;
// 2301 design ticks at 192 kHz plus causal interpolation support.
type Samples = PreparedHistory<f64, 10024>;

fn tap(
    history: &Samples,
    bank: &mut TapBank<1, 4>,
    timing: &Timing,
    write: usize,
    position: f64,
    travel: f64,
    previous_lap: &mut Option<f64>,
) -> f64 {
    // Positions just below 1 share their first slot with WIDTH.
    let base = position as usize;
    let age = (write + WIDTH - base) % WIDTH;
    let frames = history.recorded();
    let fraction = position - base as f64;
    let mut read = |age: usize| {
        // Increasing positions read towards the writer. At age two
        // the next triplet would need a future sample, so its endpoint
        // is the same three recorded frames in reverse.
        let [w, x, y, z] = bank.sequence(&timing.grid, age.saturating_sub(3));
        let (taps, next) = if age == 2 {
            ([y, x, w], None)
        } else {
            ([z, y, x], Some(w))
        };
        curved_tap(
            fraction,
            taps.map(|k| frames.mono(k)),
            next.map(|k| frames.mono(k)),
        ) * 0.5
    };
    if age >= 2 {
        *previous_lap = None;
        return read(age);
    }

    // A triplet at the writer would combine this pass and the last.
    // Only crossfade when an already running head changes sides.
    // Opposite bends can cancel to within a few millionths of a
    // sample. Resolve one sample per full lap of relative travel,
    // retaining the much finer resolution of a fresh one-way bend.
    let t = if age == 0 {
        (fraction * WIDTH as f64 / travel.max(f64::from(f32::EPSILON))).min(1.)
    } else {
        0.
    };
    let target = t * t * (3. - 2. * t);
    let mix = previous_lap.get_or_insert(target);
    let step = FADE_STEP / timing.scale;
    *mix += (target - *mix).clamp(-step, step);
    if *mix == 1.0 {
        return read(WIDTH + age);
    }
    let [a, b, c, _] = bank.sequence(&timing.grid, 0);
    let recent = curved_tap(0., [a, b, c].map(|k| frames.mono(k)), None) * 0.5;
    if *mix == 0.0 {
        return recent;
    }
    let [a, b, c, d] = std::array::from_fn(|i| frames.mono(&timing.grid.tap(WIDTH + age - i)));
    recent * (1. - *mix) + curved_tap(fraction, [a, b, c], Some(d)) * 0.5 * *mix
}

#[derive(Debug, Default)]
pub struct Voice {
    history: Samples,
    bank: TapBank<1, 4>,
    cursors: Cursors,
}

impl Voice {
    /// Reserve the full detune lap and interpolation support for this host.
    pub fn prepared(c: crate::Preparation) -> Self {
        Self {
            history: Samples::prepared(c),
            bank: Default::default(),
            cursors: Default::default(),
        }
    }

    pub fn reset(&mut self) {
        self.history.reset();
        self.cursors = Cursors::default();
    }

    pub fn process(&mut self, input: f64, speed: f64) -> f64 {
        self.at_rate(input, speed, &Timing::new(44100.))
    }

    pub fn at_rate(&mut self, input: f64, speed: f64, timing: &Timing) -> f64 {
        // Advance both positions on a common integer grid. Their
        // difference is the actual delay, in 44.1 kHz samples.
        // The first interval has the same duration as every other one.
        // Otherwise equal opposite bends leave a rate-dependent offset.
        let speed = 1. + (speed - 1.) / timing.scale;
        let Cursors {
            write,
            read,
            splice,
            previous_lap,
            travel,
        } = &mut self.cursors;
        *travel = (*travel + (speed - 1.).abs()).min(WIDTH as f64);
        splice.arm(*write, read, speed);
        *write = *write % WIDTH + 1;
        self.history.push(input);
        for head in &mut *read {
            *head = wrap(*head + speed, WIDTH);
        }
        let current = tap(
            &self.history,
            &mut self.bank,
            timing,
            *write,
            read[splice.active],
            *travel,
            previous_lap,
        );
        // Candidate heads are always clear of the writer throughout a splice.
        splice.mix(current, timing.window, |i| {
            tap(
                &self.history,
                &mut Default::default(),
                timing,
                *write,
                read[i],
                *travel,
                &mut None,
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Voice, WIDTH};

    #[test]
    fn a_nearly_integral_shift_does_not_ring_at_nyquist() {
        for rate in [44100.001, 44100. * (1. + 16. / 17.) + 0.001, 192000.] {
            let timing = super::Timing::new(rate);
            let mut voice = Voice::default();
            voice.at_rate(0.5, 1., &timing);
            for _ in 0..2048 {
                voice.at_rate(0., 1., &timing);
            }
            assert_eq!(voice.at_rate(0., 1., &timing), 0.);
        }
    }

    #[test]
    fn a_shorter_window_finishes_a_pending_splice() {
        let longer = super::Timing::new(44121.);
        let shorter = super::Timing::new(44120.);
        assert_eq!(longer.window, shorter.window + 1);
        let mut splice = super::Splice {
            active: 0,
            transition: super::Transition::Fading {
                frames: longer.window - 1,
                next: 1,
            },
        };
        assert_eq!(splice.mix(0., shorter.window, |_| 1.), 1.);
        assert_eq!(splice.active, 1);
        assert!(matches!(splice.transition, super::Transition::Idle));
    }

    #[test]
    fn unity_speed_never_replays_an_impulse_on_the_next_lap() {
        let mut voice = Voice::default();
        let storage = voice.history.allocation();
        for _ in 0..2 {
            assert_eq!(voice.process(1.0, 1.0), 0.49);
            assert_eq!(voice.process(0.0, 1.0), 0.52);
            assert_eq!(voice.process(0.0, 1.0), -0.01);
            for _ in 3..2 * WIDTH {
                assert_eq!(voice.process(0.0, 1.0), 0.0);
            }
            voice.reset();
            assert_eq!(storage, voice.history.allocation());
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
        let timing = super::Timing::new(44100.);
        for write in [1, 11, WIDTH] {
            let mut mix = None;
            let mut sample = |position| {
                super::tap(
                    &history,
                    &mut Default::default(),
                    &timing,
                    write,
                    position,
                    1.,
                    &mut mix,
                )
            };
            assert_eq!(sample(write as f64), -1.0);
            let position = super::wrap(write as f64 + 0.001, WIDTH);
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
