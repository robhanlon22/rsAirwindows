//! The eight moving read heads used by StereoDoubler and Doublelay.
use crate::propagation::{Air, curved_tap};

const WIDTH: usize = 2300;
const OFFSET: f64 = 1100.0;
const HEADS: usize = 8;

pub fn speeds(detune: f32) -> [f64; 2] {
    let amount = f64::from(detune) * 2.0 - 1.0;
    let trim = amount * amount.abs() / 40.0;
    [1.0 + trim, 1.0 - trim]
}

#[derive(Debug, Default)]
pub struct Emphasis {
    channels: [Air; 2],
    even: bool,
}

impl Emphasis {
    pub fn process(&mut self, [left, right]: [f64; 2]) -> [f64; 2] {
        let even = self.even;
        self.even = !even;
        [
            self.channels[0].process(left, even),
            self.channels[1].process(right, even),
        ]
    }
}

#[derive(Debug)]
struct Splice {
    active: usize,
    candidate: usize,
    weight: [f64; HEADS],
}

impl Default for Splice {
    fn default() -> Self {
        Self {
            active: 0,
            candidate: 4,
            weight: [0.0; HEADS],
        }
    }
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
    // Check both directions before wrapping either cursor. An offset crossing
    // arms the search for a quiet transition away from the current head.
    fn arm(&mut self, write: usize, position: f64, speed: f64) {
        if self.weight[self.active] != 0.0 {
            return;
        }
        let previous = write as f64;
        let next = previous + 1.0;
        let read = position + speed;
        let writing_past_read = wrap(next + OFFSET) > read && wrap(previous + OFFSET) < position;
        let reading_past_write = wrap(read + OFFSET) > next && wrap(position + OFFSET) < previous;
        if writing_past_read || reading_past_write {
            self.weight[self.active] = 1.0;
        }
    }

    fn mix(&mut self, taps: &[f64; HEADS]) -> f64 {
        let current = taps[self.active];
        // This sample still uses the previous candidate. Score the taps for the next one.
        let fade = (self.weight[self.candidate] * 1.57).sin();
        let output = current * fade + taps[self.candidate] * (1.0 - fade);
        for (i, &sample) in taps.iter().enumerate() {
            if i == self.active {
                continue;
            }
            let similarity = 0.5 - (current - sample).abs();
            if similarity > 0.0 {
                self.weight[i] -= similarity / OFFSET;
                // Even if the decrement rounds away, keep the last matching
                // head as the fallback for the next crossfade.
                self.candidate = i;
            }
        }
        let mut best = 1.0;
        for (i, &weight) in self.weight.iter().enumerate() {
            if i != self.active && weight < best {
                best = weight;
                self.candidate = i;
            }
        }
        if self.weight[self.candidate] < 0.0 {
            self.active = self.candidate;
            self.weight.fill(1.0);
            self.weight[self.active] = 0.0;
        }
        output
    }
}

#[derive(Debug)]
struct Cursors {
    write: usize,
    read: [f64; HEADS],
    splice: Splice,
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
        }
    }
}

#[derive(Debug)]
pub struct Voice {
    history: Box<[f64]>,
    cursors: Cursors,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            history: vec![0.0; WIDTH * 2 + 1].into_boxed_slice(),
            cursors: Cursors::default(),
        }
    }
}

impl Voice {
    pub fn reset(&mut self) {
        self.history.fill(0.0);
        self.cursors = Cursors::default();
    }

    pub fn process(&mut self, input: f64, speed: f64) -> f64 {
        let Cursors {
            write,
            read,
            splice,
        } = &mut self.cursors;
        splice.arm(*write, read[splice.active], speed);
        *write = *write % WIDTH + 1;
        // Mirror the write so a three-point read can straddle the wrap.
        self.history[*write] = input;
        self.history[*write + WIDTH] = input;
        for head in &mut *read {
            *head = wrap(*head + speed);
        }
        // Candidate reads have no side effects. Until the next splice only
        // the active head contributes to the output.
        let sample = |position| curved_tap(position, |index| self.history[index]) / 2.0;
        if splice.weight[splice.active] > 0.0 {
            splice.mix(&read.map(sample))
        } else {
            sample(read[splice.active])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Voice, WIDTH};

    #[test]
    fn unity_speed_repeats_the_startup_response_after_wrap_and_reset() {
        let mut voice = Voice::default();
        let storage = voice.history.as_ptr();
        for _ in 0..2 {
            assert_eq!(voice.process(1.0, 1.0), 0.49);
            for _ in 1..WIDTH {
                voice.process(0.0, 1.0);
            }
            assert_eq!(voice.cursors.write, WIDTH);
            voice.process(0.0, 1.0);
            assert_eq!(voice.cursors.write, 1);
            voice.reset();
            assert_eq!(storage, voice.history.as_ptr());
        }
    }

    #[test]
    fn last_matching_head_wins_when_all_weights_round_to_one() {
        let mut splice = super::Splice {
            weight: [1.0; 8],
            ..Default::default()
        };
        let mut taps = [1.0; 8];
        taps[0] = 0.0;
        taps[1] = 0.5 - f64::EPSILON;
        taps[5] = taps[1];
        splice.mix(&taps);
        assert_eq!(splice.weight, [1.0; 8]);
        assert_eq!(splice.candidate, 5);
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
