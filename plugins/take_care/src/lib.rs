//! TakeCare · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    clip::{Curve, Lookahead},
    math, noise, ramp,
    reverb::{Clock, Resampler, diffuse_three},
};

use std::{
    array,
    f64::consts::{PI, TAU},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "TakeCare",
    "rstcar",
    &[
        Parameter::new("Speed", 0.15),
        Parameter::new("Rando", 0.5),
        Parameter::new("Depth", 0.5),
        Parameter::new("Regen", 0.5),
        Parameter::new("Derez", 0.5),
        Parameter::new("Buffer", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

type Frame = [f64; 2];
type Cells = [Frame; 9];
const INITIAL_LENGTH: u32 = 8192;

#[derive(Debug, Clone, Copy)]
struct Tap {
    first: usize,
    second: usize,
    fraction: f64,
}

impl Tap {
    fn new(cursor: u32, last: u32, offset: f64) -> Self {
        // Compare before truncating. A fractional position just beyond the
        // final slot wraps to zero, even if its integer part is still last.
        let index = |position: f64| {
            if position > f64::from(last) {
                (position - f64::from(last + 1)) as usize
            } else {
                position as usize
            }
        };
        let position = f64::from(cursor) + offset;
        Self {
            first: index(position),
            second: index(position + 1.0),
            fraction: offset.fract(),
        }
    }
}

/// The grid writes all 18 samples at one shared position. Its length moves
/// one slot per tick without clearing history. At zero modulation an impulse
/// returns after exactly `last` ticks. Slot zero follows slot `last`.
#[derive(Debug)]
struct DelayGrid {
    history: Box<[Cells]>,
    cursor: u32,
    last: u32,
}

impl Default for DelayGrid {
    fn default() -> Self {
        Self {
            history: vec![[[0.0; 2]; 9]; 32772].into_boxed_slice(),
            cursor: 1,
            last: INITIAL_LENGTH,
        }
    }
}

impl DelayGrid {
    fn reset(&mut self) {
        self.history.fill([[0.0; 2]; 9]);
        self.cursor = 1;
        self.last = INITIAL_LENGTH;
    }

    fn advance(&mut self, target: u32, depth: f64, angle: f64) -> GridTick<'_> {
        if self.last < target {
            self.last += 1;
        } else if self.last > target {
            self.last -= 1;
        }
        let write = self.cursor as usize;
        self.cursor = if self.cursor >= self.last {
            0
        } else {
            self.cursor + 1
        };
        let taps = array::from_fn(|i| {
            let offset = ((angle + PI / 9.0 * i as f64).sin() + 1.0) * depth * f64::from(self.last);
            Tap::new(self.cursor, self.last, offset)
        });
        GridTick {
            history: &mut self.history,
            write,
            taps,
        }
    }
}

/// One set of read positions for all three stages of both channels.
struct GridTick<'a> {
    history: &'a mut [Cells],
    write: usize,
    taps: [Tap; 9],
}

impl GridTick<'_> {
    fn stage(&mut self, ch: usize, cells: [usize; 3], input: [f64; 3]) -> [f64; 3] {
        array::from_fn(|i| {
            let cell = cells[i];
            self.history[self.write][cell][ch] = input[i];
            let tap = self.taps[cell];
            self.history[tap.first][cell][ch] * (1.0 - tap.fraction)
                + self.history[tap.second][cell][ch] * tap.fraction
        })
    }
}

#[derive(Default)]
struct Diffuser {
    grid: DelayGrid,
    feedback: [[f64; 3]; 2],
    previous: Frame,
}

impl Diffuser {
    fn reset(&mut self) {
        self.grid.reset();
        self.feedback = Default::default();
        self.previous = Frame::default();
    }

    fn tick(&mut self, input: Frame, regen: f64, target: u32, depth: f64, angle: f64) -> Frame {
        let mut tick = self.grid.advance(target, depth, angle);
        let [l, r] = input.map(|x| (x * 0.5).clamp(-PI * 0.5, PI * 0.5).sin());
        let feed = |x: f64, f: [f64; 3]| f.map(|y| x + (y * regen).clamp(-PI, PI));
        let row1 = tick.stage(0, [0, 1, 2], feed(l, self.feedback[0]));
        let row2 = tick.stage(0, [3, 4, 5], diffuse_three(row1));
        let row3 = tick.stage(0, [6, 7, 8], diffuse_three(row2));
        let col3 = tick.stage(1, [2, 5, 8], feed(r, self.feedback[1]));
        let col2 = tick.stage(1, [1, 4, 7], diffuse_three(col3));
        let col1 = tick.stage(1, [0, 3, 6], diffuse_three(col2));

        self.feedback[0].fill((col1[2] + col2[2]) * -2.0 + col3[2]);
        self.feedback[1].fill((row1[0] + row2[0]) * -2.0 + row3[0]);
        for (feedback, previous) in self.feedback.iter_mut().zip(&mut self.previous) {
            let first = feedback[0];
            feedback[0] = (first + first + first + previous.abs()) * 0.25;
            *previous = feedback[0];
        }
        [row3, col1].map(|[a, b, c]| (a + b + c) * 0.03125)
    }
}

struct Modulation {
    phase: f64,
    speed_factor: f64,
    depth: f64,
}

impl Default for Modulation {
    fn default() -> Self {
        Self {
            phase: 0.0,
            speed_factor: 0.4294967295,
            depth: 0.0,
        }
    }
}

impl Modulation {
    fn advance(&mut self, speed: f64, random: f64, target: f64, seed: u32) {
        self.phase += self.speed_factor * speed;
        if self.phase > TAU {
            self.phase -= TAU;
            self.speed_factor = 1.0 - random + f64::from(seed) * 6.18e-10 * random;
        }
        self.depth = self.depth * 0.99 + target * 0.01;
    }
}

struct Levels {
    rate: f64,
    gain: f64,
    wet: f64,
}

impl Default for Levels {
    fn default() -> Self {
        Self {
            rate: 0.5,
            gain: 1.0,
            wet: 1.0,
        }
    }
}

#[derive(Default)]
struct State {
    diffuser: Diffuser,
    modulation: Modulation,
    sampler: Resampler,
    clip: [Lookahead; 2],
    levels: Levels,
    noise: noise::Stereo,
}

fn decode(clip: &mut Lookahead, input: f64) -> f64 {
    const CURVE: Curve = Curve {
        threshold: 0.99,
        edge: 0.79,
        sustain: 0.2,
        hardness: 0.79,
        softness: 0.2,
    };
    // TakeCare decodes the newly clipped sample. The corrected previous
    // sample influences the next transition but never reaches the output.
    clip.soft_clip(input.clamp(-4.0, 4.0), CURVE, Precision::Double);
    (clip.previous() * 0.7).asin()
}

impl Kernel<8> for State {
    fn reset(&mut self) {
        self.diffuser.reset();
        self.modulation = Default::default();
        self.sampler = Default::default();
        self.clip = Default::default();
        self.levels = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        &[speed, random, depth, regen, rate, buffer, gain, wet]: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let speed = f64::from(speed).powf(5.0) * 0.1;
        let random = f64::from(random).powf(3.0) * 0.99;
        let depth = f64::from(depth).powf(2.0) * 0.5;
        let regen = f64::from(regen) * 0.0625;
        let target = (f64::from(buffer).powf(3.0) * 32510.0 + 256.0) as u32;
        let mut clock = Clock::new(rate, Some(math::scale(sample_rate)));
        let previous = std::mem::replace(
            &mut self.levels,
            Levels {
                rate: clock.step,
                gain: f64::from(gain),
                wet: 1.0 - (1.0 - f64::from(wet)).powf(2.0),
            },
        );
        for (l, r, ramp) in ramp::frames(left, right) {
            let dry = self.noise.input(*l, *r);
            // The clock mode and interpolation trim belong to the block.
            // Only the rate itself follows the per-sample ramp.
            clock.step = ramp.between(previous.rate, self.levels.rate);
            if let Some(input) = self.sampler.accumulate(dry, &clock) {
                let vibrato = &mut self.modulation;
                vibrato.advance(speed, random, depth, self.noise.left);
                let output = self
                    .diffuser
                    .tick(input, regen, target, vibrato.depth, vibrato.phase);
                self.sampler
                    .push(array::from_fn(|ch| decode(&mut self.clip[ch], output[ch])));
            }
            let gain = ramp.between(previous.gain, self.levels.gain);
            let wet = ramp.between(previous.wet, self.levels.wet);
            let output = self.sampler.interpolate(&clock, -0.25).map(|x| x * gain);
            [*l, *r] = self.noise.output(math::mix(dry, output, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_cursor_moves_all_nine_cells_and_both_channels() {
        let mut grid = DelayGrid {
            last: 2,
            ..Default::default()
        };
        for tick in 0..=2 {
            let mut grid_tick = grid.advance(2, 0.0, 0.0);
            for ch in 0..2 {
                for row in [[0, 1, 2], [3, 4, 5], [6, 7, 8]] {
                    let values = row.map(|cell| (1 + cell + 9 * ch) as f64);
                    let input = if tick == 0 { values } else { [0.0; 3] };
                    let output = grid_tick.stage(ch, row, input);
                    assert_eq!(output, if tick == 2 { values } else { [0.0; 3] });
                }
            }
        }
    }

    #[test]
    fn shortening_writes_the_old_slot_and_reset_clears_it_in_place() {
        let mut grid = DelayGrid {
            cursor: 4,
            last: 4,
            ..Default::default()
        };
        let storage = grid.history.as_ptr();
        grid.advance(1, 0.0, 0.0)
            .stage(0, [0, 1, 2], [1.0, 2.0, 3.0]);
        assert_eq!((grid.last, grid.cursor), (3, 0));
        assert_eq!(grid.history[4][0][0], 1.0);
        grid.advance(6, 0.0, 0.0);
        assert_eq!((grid.last, grid.cursor), (4, 1));
        grid.reset();
        assert_eq!((grid.last, grid.cursor), (INITIAL_LENGTH, 1));
        assert_eq!(grid.history.as_ptr(), storage);
        assert_eq!(grid.history[4][0][0], 0.0);
    }

    #[test]
    fn fractional_read_wraps_before_truncating_the_position() {
        let tap = Tap::new(4, 4, 0.5);
        assert_eq!((tap.first, tap.second, tap.fraction), (0, 0, 0.5));
    }
}
