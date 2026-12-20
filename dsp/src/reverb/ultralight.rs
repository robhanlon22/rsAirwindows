//! Ultralight delay lines, predelay taps and the stereo feedback network.

use std::{array, ops::Range};

type Frame = [f32; 2];
type Lanes = [Frame; 4];

/// The tank runs at up to 48 kHz. Only its input and return cross the
/// rate boundary. Account for every sample and split boundary samples
/// between both integration windows instead of skipping a host frame.
#[derive(Debug, Default)]
pub struct RoomClock {
    phase: f64,
    sum: [f64; 2],
    previous: Frame,
    current: Frame,
}

impl RoomClock {
    pub fn step(rate: f64) -> f64 {
        (48000. / rate).min(1.)
    }

    pub fn accumulate(&mut self, input: [f64; 2], step: f64) -> Option<Frame> {
        self.phase += step;
        let carry = (self.phase - 1.).max(0.);
        for (sum, x) in self.sum.iter_mut().zip(input) {
            *sum += x * (step - carry);
        }
        if self.phase < 1. {
            return None;
        }
        self.phase = carry;
        let integrated = std::mem::replace(&mut self.sum, input.map(|x| x * carry));
        Some(integrated.map(|x| x as f32))
    }

    pub fn push(&mut self, wet: Frame) {
        self.previous = std::mem::replace(&mut self.current, wet);
    }

    pub fn mix(&self, dry: [f64; 2], wet: f32) -> [f64; 2] {
        let wet = f64::from(wet);
        array::from_fn(|i| {
            let previous = f64::from(self.previous[i]);
            let current = f64::from(self.current[i]);
            let room = previous + (current - previous) * self.phase;
            dry[i] * (1. - wet) + room * wet
        })
    }
}

/// Predelay with a variable length. The room uses fixed lines.
pub type Delay<const CHANNELS: usize = 2> = super::VariableDelay<[f32; CHANNELS]>;

impl<const CHANNELS: usize> Delay<CHANNELS>
where
    [f32; CHANNELS]: Default,
{
    pub fn allpass(&mut self, input: [f32; CHANNELS], length: usize) -> [f32; CHANNELS] {
        // A shortened all-pass can read behind the cursor before wrapping.
        let cursor = self.line.write;
        let next = if cursor >= length {
            cursor - length
        } else {
            cursor + 1
        };
        let delayed = self.read(next);
        let write = array::from_fn(|ch| input[ch] - delayed[ch] * 0.5);
        let output = self.push(write, length);
        array::from_fn(|ch| write[ch] * 0.5 + output[ch])
    }
}

/// A room line always plays its entire buffer. Only the predelay needs
/// to track which writes survive a change in length.
#[derive(Debug)]
pub struct FixedDelay<const CHANNELS: usize = 2> {
    samples: Box<[[f32; CHANNELS]]>,
    write: usize,
}

impl<const CHANNELS: usize> FixedDelay<CHANNELS> {
    pub fn new(length: usize) -> Self {
        Self {
            samples: vec![[0.0; CHANNELS]; length + 1].into_boxed_slice(),
            write: usize::from(length != 0),
        }
    }

    pub fn reset(&mut self) {
        self.samples.fill([0.; CHANNELS]);
        self.write = usize::from(self.samples.len() > 1);
    }

    fn next(&self) -> usize {
        let next = self.write + 1;
        if next == self.samples.len() { 0 } else { next }
    }

    #[inline]
    pub fn process(&mut self, input: [f32; CHANNELS]) -> [f32; CHANNELS] {
        self.samples[self.write] = input;
        self.write = self.next();
        self.samples[self.write]
    }
}

impl FixedDelay<2> {
    fn excite(&mut self, input: Frame, feedback: Frame, furnished: bool) -> Frame {
        if !furnished {
            return self.process(array::from_fn(|ch| input[ch] + feedback[ch]));
        }
        // Here the feedback enters between the two halves of the all-pass.
        let delayed = self.samples[self.next()];
        let write = array::from_fn(|ch| {
            let sample = (f64::from(input[ch]) - f64::from(delayed[ch]) * 0.5) as f32;
            sample + feedback[ch]
        });
        let output = self.process(write);
        array::from_fn(|ch| write[ch] * 0.5 + output[ch])
    }
}

/// The last delay is the full predelay. Three successive square roots
/// select the prime lengths for all-pass sections Q, R and S in that order.
pub fn delay_lengths(control: f32) -> [usize; 4] {
    const PRIME: [u16; 999] = crate::taps::Positions::OddPrimes.starting_at(3);
    let mut index = control * 998.0;
    let mut lengths = [0; 4];
    lengths[3] = usize::from(PRIME[index as usize]);
    for length in &mut lengths[..3] {
        index = f64::from(index * 81.408).sqrt() as f32;
        *length = usize::from(PRIME[index as usize]);
    }
    lengths
}

/// The main predelay feeds three all-passes in series.
/// Ultralight2 runs a stereo pair and Ultralight3 sends a mono sum.
#[derive(Debug)]
pub struct Predelay<const CHANNELS: usize> {
    lines: [Delay<CHANNELS>; 4],
    previous: [[f32; CHANNELS]; 4],
}

impl<const CHANNELS: usize> Default for Predelay<CHANNELS>
where
    [f32; CHANNELS]: Default,
{
    fn default() -> Self {
        let maximum = delay_lengths(1.0);
        Self {
            lines: maximum.map(|length| Delay::with_span(length, maximum[3] + 1)),
            previous: [[0.0; CHANNELS]; 4],
        }
    }
}

impl<const CHANNELS: usize> Predelay<CHANNELS>
where
    [f32; CHANNELS]: Default,
{
    pub fn reset(&mut self) {
        for line in &mut self.lines {
            line.reset();
        }
        self.previous = [[0.0; CHANNELS]; 4];
    }

    pub fn process(&mut self, input: [f32; CHANNELS], lengths: [usize; 4]) -> [f32; CHANNELS] {
        // Q, R and S each consume the next line's *previous* output.
        let [q, r, s, t] = lengths;
        let [_, last_r, last_s, last_t] = self.previous;
        self.previous = [
            self.lines[0].allpass(last_r, q),
            self.lines[1].allpass(last_s, r),
            self.lines[2].allpass(last_t, s),
            self.lines[3].push(input, t),
        ];
        self.previous[0]
    }
}

fn sum([a, b, c, d]: Lanes) -> Frame {
    array::from_fn(|ch| a[ch] + b[ch] + c[ch] + d[ch])
}

fn diffuse(lanes: Lanes) -> Lanes {
    let total = sum(lanes);
    lanes.map(|frame| array::from_fn(|ch| frame[ch] * 2.0 + (-total[ch])))
}

/// Limit the signal returning to a delay, after the four diffusion
/// matrices have been scaled back to unit gain. Sustained input can
/// otherwise add up even in a lossless room. Leave small tails alone.
#[inline]
pub fn feedback(sample: f32) -> f32 {
    crate::clip::soft_limit(f64::from(sample), 0.5) as f32
}

#[derive(Debug)]
pub struct Room {
    delays: [[FixedDelay; 4]; 4],
    feedback: Lanes,
    low_pass: Lanes,
    high_pass: Lanes,
}

impl Room {
    pub fn new(lengths: [[usize; 4]; 4]) -> Self {
        Self {
            delays: lengths.map(|row| row.map(FixedDelay::new)),
            feedback: [[0.0; 2]; 4],
            low_pass: [[0.0; 2]; 4],
            high_pass: [[0.0; 2]; 4],
        }
    }

    pub fn reset(&mut self) {
        for line in self.delays.iter_mut().flatten() {
            line.reset();
        }
        self.feedback = [[0.0; 2]; 4];
        self.low_pass = [[0.0; 2]; 4];
        self.high_pass = [[0.0; 2]; 4];
    }

    /// Return the unscaled sum so each output path can keep its precision.
    pub fn process(&mut self, input: Frame, decay: f32, furnished: usize) -> Frame {
        let mut taps = array::from_fn(|lane| {
            let feedback = self.feedback[lane].map(|x| feedback(x * decay));
            self.delays[0][lane].excite(input, feedback, lane < furnished)
        });
        for row in &mut self.delays[1..] {
            taps = diffuse(taps);
            for (tap, line) in taps.iter_mut().zip(row) {
                *tap = line.process(*tap);
            }
        }
        self.feedback = diffuse(taps);
        sum(taps)
    }

    // Each version uses different lane ranges and applies the two filters
    // in a different order. Inactive histories retain their last values.
    pub fn damp_highs(&mut self, lanes: Range<usize>) {
        for lane in lanes {
            for ch in 0..2 {
                let sample = &mut self.feedback[lane][ch];
                *sample = (*sample + self.low_pass[lane][ch]) * 0.5;
                self.low_pass[lane][ch] = *sample;
            }
        }
    }

    pub fn damp_lows(&mut self, lanes: Range<usize>, memory: f32, amount: f32, gain: f32) {
        for lane in lanes {
            for ch in 0..2 {
                let history = &mut self.high_pass[lane][ch];
                *history *= memory;
                self.feedback[lane][ch] -= *history * amount;
                *history += self.feedback[lane][ch];
                self.feedback[lane][ch] *= gain;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_room_integrates_every_host_frame_and_keeps_fractional_time() {
        for rate in [48000., 48001., 88200., 96000., 132300., 192000.] {
            let step = RoomClock::step(rate);
            let mut clock = RoomClock::default();
            let mut ticks = 0;
            let mut sum = 0.;
            for i in 0..16384 {
                let x = if i % 2 == 0 { 1. } else { -1. };
                if let Some([dc, ac]) = clock.accumulate([1., x], step) {
                    assert_eq!(dc, 1.);
                    ticks += 1;
                    sum += f64::from(ac);
                }
            }
            assert!((f64::from(ticks) + clock.phase - 16384. * step).abs() < 1e-8);
            assert!((sum + clock.sum[1]).abs() < 1e-3);
        }
    }

    #[test]
    fn predelay_taps_follow_q_r_s_t_order() {
        assert_eq!(delay_lengths(0.0), [3, 3, 3, 3]);
        assert_eq!(delay_lengths(0.54), [1297, 743, 571, 3907]);
        assert_eq!(delay_lengths(1.0), [1873, 887, 617, 7919]);
    }

    #[test]
    fn a_shorter_mono_predelay_reads_the_old_tail_before_wrapping() {
        let mut delay = Delay::<1>::new(10);
        for _ in 0..10 {
            delay.push([0.0], 10);
        }
        delay.push([0.125], 10);
        for slot in 1..=8 {
            let sample = if slot == 6 { 0.25 } else { 0.0 };
            delay.push([sample], 10);
        }
        assert_eq!(delay.allpass([1.0], 3), [0.5625]);
        assert_eq!(delay.line.samples[9], [0.875]);
        assert_eq!(delay.line.write, 0);
    }

    #[test]
    fn shortening_an_allpass_preserves_the_pre_wrap_read() {
        let mut delay = Delay::new(5);
        let storage = delay.line.samples.as_ptr();
        for x in [1.0, 2.0, 3.0, 4.0] {
            delay.push([x, -x], 5);
        }
        // Cursor 5 reads slot 3, writes slot 5, then wraps to slot 0.
        assert_eq!(delay.allpass([6.0, -6.0], 2), [2.25, -2.25]);
        assert_eq!(delay.line.write, 0);
        delay.reset();
        assert_eq!(delay.line.samples.as_ptr(), storage);
        assert_eq!(delay.line.write, 1);
        assert_eq!(delay.allpass([0.0; 2], 2), [0.0; 2]);
    }

    #[test]
    fn zero_length_lines_pass_through_before_and_after_reset() {
        let mut line = Delay::<1>::new(0);
        assert_eq!(line.push([0.25], 0), [0.25]);
        line.reset();
        assert_eq!(line.push([-0.5], 0), [-0.5]);

        let mut fixed = FixedDelay::<1>::new(0);
        assert_eq!(fixed.process([0.25]), [0.25]);
        fixed.reset();
        assert_eq!(fixed.process([-0.5]), [-0.5]);
    }
}
