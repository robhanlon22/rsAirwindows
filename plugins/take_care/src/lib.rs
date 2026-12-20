//! TakeCare · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    clip::{Curve, Lookahead},
    noise, ramp,
    reverb::{Clock, Resampler, diffuse_three},
};
use std::{
    array,
    f64::consts::{PI, TAU},
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<State, 8, airwindows_dsp::reverb::Depth<7>>;

type Frame = [f64; 2];
// Two taps of each input stage receive the identical feedback sample.
// Share that recording, keeping both modulated read positions independent.
// The left input enters cells 0,1,2 and the right enters cells 2,5,8.
type Cells = [[f64; 8]; 2];
const SLOT: [[usize; 9]; 2] = [[0, 1, 1, 2, 3, 4, 5, 6, 7], [0, 1, 2, 3, 4, 5, 6, 7, 5]];
const MIN_LENGTH: u32 = 256;
const SPAN: u32 = 32_510;
const MAX_LENGTH: usize = (MIN_LENGTH + SPAN) as usize;
const INITIAL_LENGTH: u32 = 8192;

#[derive(Debug, Clone, Copy)]
struct Tap {
    first: usize,
    second: usize,
    fraction: f64,
}

impl Tap {
    fn new(cursor: u32, last: u32, offset: f64) -> Self {
        // An offset between the last slot and zero still needs both
        // neighbors. Only wrap the integer part of the offset.
        let base = cursor + offset as u32;
        let first = if base > last { base - (last + 1) } else { base };
        let second = if first == last { 0 } else { first + 1 };
        Self {
            first: first as usize,
            second: second as usize,
            fraction: offset.fract(),
        }
    }
}

/// The grid writes all 16 recordings at one shared position. Its length moves
/// one slot per tick. At zero modulation an impulse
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
            history: vec![Cells::default(); MAX_LENGTH + 1].into_boxed_slice(),
            cursor: 1,
            last: INITIAL_LENGTH,
        }
    }
}

impl DelayGrid {
    fn reset(&mut self) {
        // Growth clears each newly exposed cell before the first read.
        self.history[..=INITIAL_LENGTH as usize].fill(Cells::default());
        self.cursor = 1;
        self.last = INITIAL_LENGTH;
    }

    fn advance(&mut self, target: u32, depth: f64, angle: f64) -> GridTick<'_> {
        if self.last < target {
            self.last += 1;
            // Only this slot has been outside the current ring. Never
            // replay what it held before the buffer was shortened.
            self.history[self.last as usize] = Default::default();
        } else if self.last > target {
            self.last -= 1;
        }
        let write = self.cursor as usize;
        self.cursor = if self.cursor >= self.last {
            0
        } else {
            self.cursor + 1
        };
        let taps = if depth == 0. {
            [Tap::new(self.cursor, self.last, 0.); 9]
        } else {
            array::from_fn(|i| {
                let offset =
                    ((angle + PI / 9. * i as f64).sin() + 1.) * depth * f64::from(self.last);
                Tap::new(self.cursor, self.last, offset)
            })
        };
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
            let slot = SLOT[ch][cell];
            self.history[self.write][ch][slot] = input[i];
            let tap = self.taps[cell];
            self.history[tap.first][ch][slot] * (1.0 - tap.fraction)
                + self.history[tap.second][ch][slot] * tap.fraction
        })
    }
}

#[derive(Default)]
struct Diffuser {
    grid: DelayGrid,
    feedback: [[f64; 2]; 2],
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
        let feed = |x: f64, f: [f64; 2]| {
            let [a, b] = f.map(|y| x + (y * regen).clamp(-PI, PI));
            [a, b, b]
        };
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
        // Let a release reach zero before the modulation can stall
        // in the subnormal range. The clock keeps running at zero depth.
        if self.depth < 2. * f64::MIN_POSITIVE {
            self.depth = 0.;
        }
    }
}

#[derive(Default)]
struct State {
    diffuser: Diffuser,
    modulation: Modulation,
    sampler: Resampler,
    random: noise::Stereo,
    clip: [Lookahead; 2],
    levels: ramp::Controls<2>,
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
        self.random = Default::default();
        self.clip = Default::default();
        self.levels = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        &[speed, random, depth, regen, rate, buffer, gain, _]: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let speed = f64::from(speed).powf(5.0) * 0.1;
        let random = f64::from(random).powf(3.0) * 0.99;
        let depth = f64::from(depth).powf(2.0) * 0.5;
        let regen = f64::from(regen) * 0.0625;
        let target = (f64::from(buffer).powf(3.0) * f64::from(SPAN) + f64::from(MIN_LENGTH)) as u32;
        let mut clock = Clock::room(rate);
        let levels = [clock.step, f64::from(gain)];
        for (l, r) in left.iter_mut().zip(right) {
            let frame = self.noise.input(*l, *r);
            // Mode and trim belong to the requested subdivision. Advance
            // the continuous changes at a fixed speed across host splits.
            let [step, gain] = self.levels.follow(levels, sample_rate);
            clock.step = step;
            if let Some(input) = self.sampler.accumulate(frame, &clock) {
                let vibrato = &mut self.modulation;
                vibrato.advance(speed, random, depth, self.random.left);
                let output = self
                    .diffuser
                    .tick(input, regen, target, vibrato.depth, vibrato.phase);
                self.sampler
                    .push(array::from_fn(|ch| decode(&mut self.clip[ch], output[ch])));
            }
            let output = self.sampler.interpolate(&clock, -0.25).map(|x| x * gain);
            self.random.advance();
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modulation_reaches_zero_without_stopping_the_clock() {
        let mut moving = Modulation::default();
        let mut off = Modulation::default();
        moving.advance(0.1, 0.5, 0.5, 123);
        off.advance(0.1, 0.5, 0., 123);
        for seed in 0..80_000 {
            moving.advance(0.1, 0.5, 0., seed);
            off.advance(0.1, 0.5, 0., seed);
            assert!(!moving.depth.is_subnormal());
        }
        assert_eq!(moving.depth, 0.);
        assert_eq!(
            (moving.phase, moving.speed_factor),
            (off.phase, off.speed_factor)
        );
        moving.advance(0.1, 0.5, 0.5, 20);
        assert_eq!(moving.depth, 0.005);
    }

    #[test]
    fn a_single_cursor_moves_all_nine_cells_and_both_channels() {
        let mut grid = DelayGrid {
            last: 2,
            ..Default::default()
        };
        for tick in 0..=2 {
            let mut grid_tick = grid.advance(2, 0.0, 0.0);
            for (ch, slots) in SLOT.iter().enumerate() {
                for row in [[0, 1, 2], [3, 4, 5], [6, 7, 8]] {
                    let values = row.map(|cell| (1 + slots[cell] + 8 * ch) as f64);
                    let input = if tick == 0 { values } else { [0.0; 3] };
                    let output = grid_tick.stage(ch, row, input);
                    assert_eq!(output, if tick == 2 { values } else { [0.0; 3] });
                }
            }
        }
    }

    #[test]
    fn fully_extended_grid_wraps_inside_its_allocation() {
        let last = MIN_LENGTH + SPAN;
        let mut grid = DelayGrid {
            last: last - 1,
            cursor: last - 1,
            ..Default::default()
        };
        grid.advance(last, 0.5, PI * 0.5)
            .stage(0, [0, 1, 2], [1., 2., 2.]);
        assert_eq!(grid.cursor, last);
        grid.advance(last, 0.5, PI * 0.5)
            .stage(1, [2, 5, 8], [1., 2., 2.]);
        assert_eq!(grid.cursor, 0);
        assert_eq!(grid.history[last as usize][1][5], 2.);
    }

    #[test]
    fn shared_sends_keep_both_modulated_read_positions() {
        let mut grid = DelayGrid {
            last: 29,
            ..Default::default()
        };
        let mut history = [[[0.; 2]; 9]; 30];
        for i in 0..100 {
            let mut tick = grid.advance(29, 0.45, f64::from(i) * 0.17);
            for (ch, cells) in [[0, 1, 2], [2, 5, 8]].into_iter().enumerate() {
                let x = (i as usize + 100 * ch) as f64;
                let input = [x * 2., x, x];
                let actual = tick.stage(ch, cells, input);
                for (lane, cell) in cells.into_iter().enumerate() {
                    let tap = tick.taps[cell];
                    history[tick.write][cell][ch] = input[lane];
                    let want = history[tap.first][cell][ch] * (1. - tap.fraction)
                        + history[tap.second][cell][ch] * tap.fraction;
                    assert_eq!(actual[lane].to_bits(), want.to_bits());
                }
            }
        }
    }

    #[test]
    fn growing_the_ring_discards_the_hidden_slot_and_reset_reuses_storage() {
        let mut grid = DelayGrid {
            cursor: 4,
            last: 4,
            ..Default::default()
        };
        let storage = grid.history.as_ptr();
        grid.advance(1, 0.0, 0.0)
            .stage(0, [0, 1, 2], [1.0, 2.0, 2.0]);
        assert_eq!((grid.last, grid.cursor), (3, 0));
        assert_eq!(grid.history[4][0][0], 1.0);
        grid.advance(6, 0.0, 0.0);
        assert_eq!((grid.last, grid.cursor), (4, 1));
        assert_eq!(grid.history[4][0][0], 0.);
        let hidden = INITIAL_LENGTH as usize + 1;
        grid.history[hidden][0][0] = 1.;
        grid.history[hidden - 1][0][0] = 2.;
        grid.reset();
        assert_eq!(grid.history[hidden - 1][0][0], 0.);
        assert_eq!((grid.last, grid.cursor), (INITIAL_LENGTH, 1));
        assert_eq!(grid.history.as_ptr(), storage);
        assert_eq!(grid.history[4][0][0], 0.0);
        grid.advance(INITIAL_LENGTH + 1, 0., 0.);
        assert_eq!(grid.history[hidden][0][0], 0.);
    }

    #[test]
    fn fractional_read_interpolates_between_the_last_slot_and_zero() {
        let mut grid = DelayGrid {
            cursor: 3,
            last: 4,
            ..Default::default()
        };
        grid.history[4][0][0] = 1.;
        grid.history[0][0][0] = -0.5;
        let mut tick = grid.advance(4, 0.125, 0.);
        let output = tick.stage(0, [0, 1, 2], [0.; 3]);
        assert_eq!(output[0], 0.25);
    }
}
