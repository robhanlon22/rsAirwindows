//! Ultralight delay lines, predelay taps and the stereo feedback network.

use crate::ramp::{Control, Switch};
use std::{array, ops::Range};

const RATE: f64 = 48000.;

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
        let input = super::room_send(input);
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

/// Retune two reads of a single recording. A shortened allpass must
/// use the same delayed value for the subtraction and the output,
/// even when the new length would have wrapped the old cursor.
#[derive(Debug)]
pub struct Delay<const CHANNELS: usize = 2> {
    history: super::VariableDelay<[f32; CHANNELS]>,
    heads: crate::ramp::Crossfade<usize>,
}

impl<const CHANNELS: usize> Delay<CHANNELS>
where
    [f32; CHANNELS]: Default,
{
    pub fn new(maximum: usize) -> Self {
        Self {
            history: super::VariableDelay::new(maximum),
            heads: Default::default(),
        }
    }

    pub fn reset(&mut self) {
        self.history.reset();
        self.heads = Default::default();
    }

    #[inline]
    fn read(&mut self, input: [f32; CHANNELS], length: usize) -> [f32; CHANNELS] {
        let (a, b, mix) = self.heads.advance(length, RATE);
        let tap = |age| {
            if age == 0 {
                input
            } else {
                self.history.past(age)
            }
        };
        let old = tap(a);
        if a == b {
            return old;
        }
        let new = tap(b);
        array::from_fn(|ch| old[ch] + (new[ch] - old[ch]) * mix as f32)
    }

    pub fn push(&mut self, input: [f32; CHANNELS], length: usize) -> [f32; CHANNELS] {
        let delayed = self.read(input, length);
        self.history.record(input);
        delayed
    }

    pub fn allpass(&mut self, input: [f32; CHANNELS], length: usize) -> [f32; CHANNELS] {
        debug_assert!(length > 0);
        let delayed = self.read(input, length);
        let write: [f32; CHANNELS] = array::from_fn(|ch| input[ch] - delayed[ch] * 0.5);
        self.history.record(write);
        array::from_fn(|ch| write[ch] * 0.5 + delayed[ch])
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
    fn excite(&mut self, input: Frame, feedback: Frame, coefficient: f32) -> Frame {
        if coefficient == 0. {
            return self.process(array::from_fn(|ch| input[ch] + feedback[ch]));
        }
        // Here the feedback enters between the two halves of the all-pass.
        let delayed = self.samples[self.next()];
        let write = array::from_fn(|ch| {
            let sample =
                (f64::from(input[ch]) - f64::from(delayed[ch]) * f64::from(coefficient)) as f32;
            sample + feedback[ch]
        });
        let output = self.process(write);
        array::from_fn(|ch| write[ch] * coefficient + output[ch])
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
    bypass: crate::ramp::Switch,
}

impl<const CHANNELS: usize> Default for Predelay<CHANNELS>
where
    [f32; CHANNELS]: Default,
{
    fn default() -> Self {
        let maximum = delay_lengths(1.0);
        Self {
            lines: maximum.map(Delay::new),
            bypass: Default::default(),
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
        self.bypass = Default::default();
    }

    pub fn process(
        &mut self,
        input: [f32; CHANNELS],
        lengths: [usize; 4],
        bypass: bool,
    ) -> [f32; CHANNELS] {
        // Q, R and S each consume the next line's *previous* output.
        let [q, r, s, t] = lengths;
        let [_, last_r, last_s, last_t] = self.previous;
        self.previous = [
            self.lines[0].allpass(last_r, q),
            self.lines[1].allpass(last_s, r),
            self.lines[2].allpass(last_t, s),
            self.lines[3].push(input, t),
        ];
        let mix = self.bypass.advance(bypass, RATE) as f32;
        array::from_fn(|ch| input[ch] * mix + self.previous[0][ch] * (1. - mix))
    }
}

fn sum([a, b, c, d]: Lanes) -> Frame {
    array::from_fn(|ch| a[ch] + b[ch] + c[ch] + d[ch])
}

fn diffuse(lanes: Lanes) -> Lanes {
    let total = sum(lanes);
    lanes.map(|frame| array::from_fn(|ch| frame[ch] * 2.0 + (-total[ch])))
}

/// Limit the energy returning through the four lanes in each channel.
/// A single strong echo may pass at full level. When all four build up
/// together the knee is still 0.5 per lane, approaching 1.0 at overload.
#[inline]
pub fn feedback<const N: usize>(mut lanes: [[f32; N]; 4], decay: f32) -> [[f32; N]; 4] {
    for ch in 0..N {
        let mut energy = 0.;
        for lane in &mut lanes {
            lane[ch] *= decay;
            let x = f64::from(lane[ch]);
            energy += x * x;
        }
        if energy > 1. {
            // Apply the soft knee to the vector length, preserving direction
            // through the orthogonal matrix. Squaring in f64 avoids overflow.
            let inv = energy.sqrt().recip();
            let gain = ((2. - inv) * inv) as f32;
            for lane in &mut lanes {
                lane[ch] *= gain;
            }
        }
    }
    lanes
}

/// A disabled wall keeps observing the return behind a closed gain.
/// The two stereo rooms use opposite filter orders. The mono room
/// has the same response and control timing with one value per lane.
#[derive(Debug)]
pub struct Damping<const N: usize> {
    low_pass: [[f32; N]; 4],
    high_pass: [[f32; N]; 4],
    treble: [Switch; 4],
    bass: [Switch; 4],
    decay: Control,
}

impl<const N: usize> Default for Damping<N> {
    fn default() -> Self {
        Self {
            low_pass: [[0.; N]; 4],
            high_pass: [[0.; N]; 4],
            treble: Default::default(),
            bass: Default::default(),
            decay: Default::default(),
        }
    }
}

impl<const N: usize> Damping<N> {
    pub fn decay(&mut self, target: f32) -> f32 {
        self.decay.at_rate(f64::from(target), RATE) as f32
    }

    pub fn highs(&mut self, taps: &mut [[f32; N]; 4], lanes: Range<usize>) {
        for (lane, row) in taps.iter_mut().enumerate() {
            let mix = self.treble[lane].advance(lanes.contains(&lane), RATE) as f32;
            for (x, state) in row.iter_mut().zip(&mut self.low_pass[lane]) {
                *state = (*x + *state) * 0.5;
                *x = *x * (1. - mix) + *state * mix;
            }
        }
    }

    pub fn lows(
        &mut self,
        taps: &mut [[f32; N]; 4],
        lanes: Range<usize>,
        memory: f32,
        amount: f32,
        gain: f32,
    ) {
        for (lane, row) in taps.iter_mut().enumerate() {
            let mix = self.bass[lane].advance(lanes.contains(&lane), RATE) as f32;
            for (x, state) in row.iter_mut().zip(&mut self.high_pass[lane]) {
                *state *= memory;
                let filtered = *x - *state * amount;
                *state += filtered;
                *x = *x * (1. - mix) + filtered * gain * mix;
            }
        }
    }
}

#[derive(Debug)]
pub struct Room {
    delays: [[FixedDelay; 4]; 4],
    feedback: Lanes,
    damping: Damping<2>,
    furnishing: [Switch; 4],
    gain: Control,
}

impl Room {
    pub fn new(lengths: [[usize; 4]; 4]) -> Self {
        Self {
            delays: lengths.map(|row| row.map(FixedDelay::new)),
            feedback: [[0.0; 2]; 4],
            damping: Default::default(),
            furnishing: Default::default(),
            gain: Default::default(),
        }
    }

    pub fn reset(&mut self) {
        for line in self.delays.iter_mut().flatten() {
            line.reset();
        }
        self.feedback = [[0.0; 2]; 4];
        self.damping = Default::default();
        self.furnishing = Default::default();
        self.gain = Default::default();
    }

    /// Return the unscaled sum so each output path can keep its precision.
    pub fn process(&mut self, input: Frame, decay: f32, furnished: usize) -> Frame {
        let decay = self.damping.decay(decay);
        let returns = feedback(self.feedback, decay);
        let mut taps = array::from_fn(|lane| {
            let coefficient = self.furnishing[lane].advance(lane < furnished, RATE) as f32 * 0.5;
            self.delays[0][lane].excite(input, returns[lane], coefficient)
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

    pub fn damp_highs(&mut self, lanes: Range<usize>) {
        self.damping.highs(&mut self.feedback, lanes);
    }

    pub fn damp_lows(&mut self, lanes: Range<usize>, memory: f32, amount: f32, gain: f32) {
        let gain = self.gain.at_rate(f64::from(gain), RATE) as f32;
        self.damping
            .lows(&mut self.feedback, lanes, memory, amount, gain);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isolated_echoes_pass_while_a_full_room_keeps_its_energy_bound() {
        let lanes = [[0.875, -1.], [0., 1.], [0., -1.], [0., 1.]];
        let limited = feedback(lanes, 1.);
        assert_eq!(limited.map(|x| x[0]), [0.875, 0., 0., 0.]);
        assert_eq!(limited.map(|x| x[1]), [-0.75, 0.75, -0.75, 0.75]);
        // Even a single overrange tap is bounded to twice the unit norm.
        let hot = feedback([[f32::MAX], [0.], [0.], [0.]], 0.0625);
        assert!((hot[0][0] - 2.).abs() < 1e-6);
    }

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
    fn shorter_allpasses_blend_before_both_halves_of_the_filter() {
        for channels in [1, 2] {
            let mut delay = Delay::new(10);
            for tick in 0..19 {
                let x = tick as f32;
                delay.push([x, if channels == 1 { 0. } else { -x }], 10);
            }
            // The old cursor would have wrapped and exposed an unrelated
            // slot. Both operations see the same interpolated history.
            let tap = 9. + (16. - 9.) / 96.;
            let expected = (1. - tap * 0.5) * 0.5 + tap;
            let scale = if channels == 1 { 0. } else { -1. };
            let output = delay.allpass([1., scale], 3);
            assert_eq!(output, [expected, scale * expected]);
            assert_eq!(delay.history.past(1)[0], 1. - tap * 0.5);
            delay.reset();
            assert_eq!(delay.allpass([0.; 2], 3), [0.; 2]);
        }
    }

    #[test]
    fn a_predelay_keeps_recording_during_a_bypass_and_reversal() {
        let mut line = Delay::<1>::new(256);
        let storage = line.history.line.samples.as_ptr();
        for i in 0..512 {
            assert_eq!(line.push([i as f32], 0), [i as f32]);
        }
        for i in 0..96 {
            let age = 192. * ((i + 1) as f32 / 96.);
            assert_eq!(line.push([(512 + i) as f32], 192), [(512 + i) as f32 - age]);
        }
        assert_eq!(line.push([608.], 192), [416.]);
        line.push([609.], 8);
        assert_eq!(line.push([610.], 192), [418.]);
        line.reset();
        assert_eq!(line.history.line.samples.as_ptr(), storage);
        assert_eq!(line.push([611.], 192), [0.]);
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
