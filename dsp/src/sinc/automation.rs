//! Slew the impulse response in sample coordinates. This also covers
//! changes of tap family, window length, trim and filter alignment.
use super::{Filter, Frame, PRIME, Spacing, TAPS, Tuning, UNPRIME};
use crate::delay::FractionalTap;
use std::ops::Range;

// The design grid never grows with the host clock. A sparse window
// cannot be stretched by multiplying the number of primes it contains.
const WIDTH: usize = 258;
const CAPACITY: usize = WIDTH * 2;
const CENTER: usize = UNPRIME[WIDTH / 2] as usize;
const LAST: usize = CENTER + UNPRIME[WIDTH - 1] as usize;

// The original circular history restarts its four independent sums at
// wrap. Keep that arithmetic boundary even in a smaller physical ring.
const HISTORY: usize = (((LAST + 1) * 192000).div_ceil(44100) + 3).next_power_of_two();
const PRIME_HISTORY: usize =
    ((PRIME[WIDTH - 1] as usize * 192000).div_ceil(44100) + 3).next_power_of_two();

pub const fn silken_latency(rate: f64) -> u32 {
    (CENTER as f64 * (rate / 44100.) + 0.5) as u32
}

// On macOS the optimizer can fuse sin and cos into a different
// libm routine. The rounding difference accumulates in a recurrence.
// Keep the same two operations in the test host and the release bundle.
#[inline(never)]
fn cosine(angle: f64) -> f64 {
    angle.cos()
}

// sin((64a+b)w) = sin(64aw)cos(bw) + cos(64aw)sin(bw).
// Two short sequences cover all 7,907 possible offsets. Both are
// constructed from the requested frequency, with no quantization.
fn rotations<const N: usize>(angle: f64) -> [(f64, f64); N] {
    let (s, c) = (angle.sin(), cosine(angle));
    let mut v = (0., 1.);
    std::array::from_fn(|_| {
        let before = v;
        v = (v.0 * c + v.1 * s, v.1 * c - v.0 * s);
        before
    })
}

pub(super) fn sinc(out: &mut [f64], offsets: &[u16; TAPS], spacing: Spacing, freq: f64) {
    let fine = rotations::<64>(freq);
    let short;
    let full;
    let coarse: &[(f64, f64)] = if spacing == Spacing::Uniform || offsets[out.len()] < 1280 {
        short = rotations::<20>(freq * 64.);
        &short
    } else {
        full = rotations::<128>(freq * 64.);
        &full
    };
    let lobe = |n: usize| {
        let (s, c) = coarse[n >> 6];
        let (t, d) = fine[n & 63];
        (s * d + c * t) / (n as f64 * freq)
    };
    match spacing {
        Spacing::Sparse => {
            for (sample, &offset) in out.iter_mut().zip(&offsets[1..]) {
                *sample = lobe(usize::from(offset));
            }
        }
        Spacing::Uniform => {
            for (i, sample) in out.iter_mut().enumerate() {
                *sample = lobe(i + 1);
            }
        }
    }
}

/// PrimeFIR uses two disjoint coefficient rows for uniform and prime
/// spacing. Silken uses one row indexed by the padded sample offset.
/// This avoids a second delay line or another convolution per edit.
#[derive(Debug)]
pub struct Moving<const ALIGNED: bool> {
    filter: Filter,
    current: Box<[f64]>,
    target: Box<[f64]>,
    length_fraction: f64,
    positions: Box<[FractionalTap]>,
    // Dense responses get a contiguous dot product at rest. Sparse
    // primes retain indexed reads instead of walking thousands of zeros.
    settled: Box<[f64]>,
    span: Range<usize>,
    rate: f64,
    live: [Range<usize>; 2],
    next: Range<usize>,
    left: usize,
    latency: usize,
}

impl<const ALIGNED: bool> Default for Moving<ALIGNED> {
    fn default() -> Self {
        Self::allocate(192000., false)
    }
}

impl<const ALIGNED: bool> Moving<ALIGNED> {
    const ORIGINAL_MASK: usize = if ALIGNED {
        HISTORY - 1
    } else {
        PRIME_HISTORY - 1
    };

    fn allocate(rate: f64, integer: bool) -> Self {
        const {
            assert!(LAST < CAPACITY);
        }
        let (offsets, last) = if ALIGNED {
            (&UNPRIME, LAST + 1)
        } else {
            (&PRIME, usize::from(PRIME[WIDTH - 1]))
        };
        // Reserve both far-side interpolation samples. Silken writes a
        // group of four before it reads the first sample in that group.
        let support = |n: usize| (n as f64 * rate / 44100.).ceil() as usize + 3;
        let history = support(last) + if ALIGNED { 3 } else { 0 };
        let extent = if ALIGNED { LAST + 1 } else { CAPACITY };
        let positions = if integer { 0 } else { extent };
        Self {
            filter: Filter::with_capacity(offsets, WIDTH, history),
            positions: vec![FractionalTap::default(); positions].into_boxed_slice(),
            settled: vec![0.; support(if ALIGNED { last } else { WIDTH })].into_boxed_slice(),
            span: 0..0,
            rate: 0.,
            current: vec![0.; extent].into_boxed_slice(),
            target: vec![0.; extent].into_boxed_slice(),
            length_fraction: 0.,
            live: [0..0, 0..0],
            next: 0..0,
            left: 0,
            latency: 0,
        }
    }
}

impl Moving<false> {
    /// PrimeFIR runs inside a 44.1 kHz converter. Both tap families
    /// therefore address integer ages, even on higher-rate hosts.
    pub fn design_rate() -> Self {
        Self::allocate(44100., true)
    }

    pub fn tune_prime(&mut self, length: f64, freq: f32, prime: bool, rate: f64) {
        let spacing = if prime {
            Spacing::Sparse
        } else {
            Spacing::Uniform
        };
        self.tune(length.clamp(2., 256.), freq, spacing, rate);
    }
}

impl Moving<true> {
    pub fn prepared(c: crate::Preparation) -> Self {
        Self::allocate(c.rate().unwrap_or(192000.), false)
    }

    /// Advance four consecutive Silken frames in tap order during a coefficient
    /// transition. On the final tick the support can change, so let the
    /// ordinary scalar path settle the filter there.
    pub fn process_four(&mut self, input: [Frame; 4]) -> [(Frame, Frame); 4] {
        const N: usize = 4;
        const { assert!(((LAST + 1) * 192000).div_ceil(44100) + 3 + N <= HISTORY) }
        if self.left <= N {
            return input.map(|x| self.process(x));
        }
        // The spare space beyond the longest prepared tap lets us write
        // the entire group without overwriting any required history.
        let history = &mut self.filter.history;
        let frames = &mut *history.frames;
        let write = history.write;
        let mask = frames.len() - 1;
        for (i, frame) in input.into_iter().enumerate() {
            frames[write.wrapping_sub(i) & mask] = frame;
        }
        history.write = write.wrapping_sub(N) & Self::ORIGINAL_MASK;
        let steps: [f64; N] = std::array::from_fn(|k| 1. / (self.left - k) as f64);
        self.left -= N;
        let live = self.live[0].clone();
        let positions = &self.positions[live.clone()];
        let current = &mut self.current[live.clone()];
        let target = &self.target[live];
        // Preserve the four original sums, including their restart at
        // the first live tap. Independent output frames share tap reads.
        let mut partial = [[[0.; 2]; N]; 4];
        for (lane, sum) in partial.iter_mut().enumerate() {
            let mut row = [[0.; 2]; N];
            for i in (lane..positions.len()).step_by(4) {
                let x: [Frame; N] =
                    positions[i].consecutive(|age, k| frames[(write + age).wrapping_sub(k) & mask]);
                let mut gain = current[i];
                let goal = target[i];
                for k in 0..N {
                    gain += (goal - gain) * steps[k];
                    if gain.abs() < 1e-30 {
                        gain = 0.;
                    }
                    row[k][0] += x[k][0] * gain;
                    row[k][1] += x[k][1] * gain;
                }
                current[i] = gain;
            }
            *sum = row;
        }
        std::array::from_fn(|k| {
            let sum = std::array::from_fn(|ch| {
                (partial[0][k][ch] + partial[1][k][ch]) + (partial[2][k][ch] + partial[3][k][ch])
            });
            (sum, frames[(write + self.latency).wrapping_sub(k) & mask])
        })
    }

    pub fn tune_silken(&mut self, length: f64, freq: f32, rate: f64) {
        self.tune(length.clamp(2., WIDTH as f64), freq, Spacing::Sparse, rate);
    }
}

impl<const ALIGNED: bool> Moving<ALIGNED> {
    pub fn reset(&mut self) {
        self.filter.reset();
        self.filter.tuning = None;
        self.left = 0;
        self.span = 0..0;
    }

    fn prepare(&mut self, rate: f64) {
        self.rate = rate;
        let scale = rate / 44100.;
        if ALIGNED {
            self.latency = silken_latency(rate) as usize;
            // The softener itself reads the previous host frame. Supply
            // the rest of that design interval in the FIR read position.
            for (i, p) in self.positions.iter_mut().enumerate().take(LAST + 1).skip(1) {
                *p = FractionalTap::new(
                    self.latency as f64 + (i as f64 + 1. - CENTER as f64) * scale - 1.,
                );
            }
        } else if self.positions.is_empty() {
            assert_eq!(rate, 44100.);
        } else {
            let (even, sparse) = self.positions.split_at_mut(WIDTH);
            for i in 1..WIDTH {
                even[i] = FractionalTap::new(i as f64 * scale);
                sparse[i] = FractionalTap::new(f64::from(PRIME[i]) * scale);
            }
        }
    }

    // Integer window and center changes can move a sparse tap by many
    // samples. Join neighboring rows in their actual delay coordinates
    // over the final 1/32 of each step. Only a retune builds extra rows.
    fn add_row(&mut self, tuning: Tuning, mix: f64) {
        self.filter.update_taps::<true>(tuning);
        self.filter.tuning = Some(tuning);
        let n = tuning.length;
        let taps = &self.filter.taps[1..n]; // upstream skips tap zero
        let range = if ALIGNED {
            let gain = (tuning.frequency * 0.6180339887498949).sqrt() * mix;
            let pad = CENTER - usize::from(UNPRIME[tuning.center]);
            for (&weight, offset) in taps.iter().zip(&UNPRIME[1..]) {
                self.target[pad + usize::from(*offset)] += weight * gain;
            }
            pad + usize::from(UNPRIME[1])..pad + usize::from(UNPRIME[n - 1]) + 1
        } else {
            let prime = tuning.spacing == Spacing::Sparse;
            let gain = tuning.frequency.sqrt() * if prime { 0.5 } else { 0.25 } * mix;
            let start = if prime { WIDTH } else { 0 };
            let range = start + 1..start + n;
            for (dest, &weight) in self.target[range.clone()].iter_mut().zip(taps) {
                *dest += weight * gain;
            }
            range
        };
        self.next = if self.next.is_empty() {
            range
        } else {
            self.next.start.min(range.start)..self.next.end.max(range.end)
        };
    }

    fn add_window(&mut self, tuning: Tuning, weight: f64) {
        // sin(f) flattens near the upper endpoint. Cap this join at
        // pi/1024 radians (21.53 Hz) even in a two-sample window.
        let length = tuning.length as f64;
        let mut middle = crate::stages::floor_depth(length * (tuning.frequency.sin() * 0.5));
        if middle.fract() > 0. {
            let next = middle.ceil();
            let angle = (next * 2. / length).asin();
            let left = (angle - tuning.frequency).max(0.) * (1024. / std::f64::consts::PI);
            middle = middle.min(next - crate::math::smoothstep(left));
        }
        let center = middle as usize;
        let blend = middle.fract();
        self.add_row(Tuning { center, ..tuning }, weight * (1. - blend));
        if blend > 0. {
            self.add_row(
                Tuning {
                    center: center + 1,
                    ..tuning
                },
                weight * blend,
            );
        }
    }

    fn tune(&mut self, length: f64, control: f32, spacing: Spacing, rate: f64) {
        let length = crate::stages::floor_depth(length);
        let tuning = Tuning::new(length as usize, control, 1., spacing);
        let changed = self.rate != rate;
        if changed {
            self.prepare(rate);
        }
        let loaded = self.filter.tuning;
        if Some(tuning) == loaded && length.fract() == self.length_fraction {
            if changed && self.left == 0 {
                self.settle();
            }
            return;
        }
        self.length_fraction = length.fract();
        self.target[self.next.clone()].fill(0.);
        self.next = 0..0;
        self.add_window(tuning, 1. - self.length_fraction);
        if self.length_fraction > 0. {
            self.add_window(
                Tuning {
                    length: tuning.length + 1,
                    ..tuning
                },
                self.length_fraction,
            );
        }
        self.filter.tuning = Some(tuning);
        let bank = usize::from(!ALIGNED && self.next.start >= WIDTH);
        if loaded.is_none() {
            self.current.fill(0.);
            self.current[self.next.clone()].copy_from_slice(&self.target[self.next.clone()]);
            self.live = [0..0, 0..0];
            self.live[bank] = self.next.clone();
            self.settle();
        } else {
            let live = &mut self.live[bank];
            if live.start == live.end {
                *live = self.next.clone();
            } else {
                live.start = live.start.min(self.next.start);
                live.end = live.end.max(self.next.end);
            }
            self.left = ((rate * 0.002) as usize).max(1);
        }
    }

    fn settle(&mut self) {
        let live = self.live[0].clone();
        if live.start == live.end {
            self.span = 0..0;
            return;
        }
        if self.positions.is_empty() {
            // An integer Lagrange tap is [0, 1, 0, 0]. Include its zero
            // neighbors so the four-way reduction starts in the same lane.
            self.span = live.start - 1..live.end + 2;
            self.settled[self.span.clone()].fill(0.);
            for (value, &gain) in self.settled[live.clone()]
                .iter_mut()
                .zip(&self.current[live])
            {
                *value += gain;
            }
            return;
        }
        self.span =
            self.positions[live.start].support().start..self.positions[live.end - 1].support().end;
        self.settled[self.span.clone()].fill(0.);
        for i in live {
            self.positions[i].add_to(&mut self.settled, self.current[i]);
        }
    }

    fn advance(&mut self) {
        if self.left == 0 {
            return;
        }
        self.left -= 1;
        if self.left == 0 {
            for live in &mut self.live {
                self.current[live.clone()].copy_from_slice(&self.target[live.clone()]);
                *live = 0..0;
            }
            self.live[usize::from(!ALIGNED && self.next.start >= WIDTH)] = self.next.clone();
            self.settle();
        } else {
            let step = 1. / (self.left + 1) as f64;
            for live in &self.live {
                for (value, &target) in self.current[live.clone()]
                    .iter_mut()
                    .zip(&self.target[live.clone()])
                {
                    *value += (target - *value) * step;
                    // Repeated edits can keep a retired tap decaying indefinitely.
                    if value.abs() < 1e-30 {
                        *value = 0.;
                    }
                }
            }
        }
    }

    pub fn process(&mut self, input: Frame) -> (Frame, Frame) {
        self.advance();
        let history = &mut self.filter.history;
        let mask = history.frames.len() - 1;
        let write = history.write;
        history.frames[write & mask] = input;
        history.write = write.wrapping_sub(1) & Self::ORIGINAL_MASK;
        let mut partial = [[0.; 2]; 4];
        if self.left == 0 && !self.span.is_empty() {
            let start = (write + self.span.start) & mask;
            let weights = &self.settled[self.span.clone()];
            let count = weights.len().min(history.frames.len() - start);
            // Only a wrap of the original history restarts at lane zero.
            // At a physical wrap inside it, continue at the next lane.
            let restart =
                ((write + self.span.start) & Self::ORIGINAL_MASK) + count > Self::ORIGINAL_MASK;
            let offset = if restart { 0 } else { count & 3 };
            for (frames, w, lane) in [
                (&history.frames[start..], &weights[..count], 0),
                (&history.frames[..], &weights[count..], offset),
            ] {
                if w.is_empty() {
                    continue;
                }
                partial.rotate_left(lane);
                // Each of the four independent stereo sums stays in the same
                // lane, including the restart when the span wraps.
                let (samples, tail) = frames[..w.len()].as_chunks::<4>();
                let (gains, last) = w.as_chunks::<4>();
                for (x, g) in samples.iter().zip(gains) {
                    for lane in 0..4 {
                        partial[lane][0] += x[lane][0] * g[lane];
                        partial[lane][1] += x[lane][1] * g[lane];
                    }
                }
                for ((sum, pair), &gain) in partial.iter_mut().zip(tail).zip(last) {
                    sum[0] += pair[0] * gain;
                    sum[1] += pair[1] * gain;
                }
                partial.rotate_right(lane);
            }
        } else if !ALIGNED && self.rate == 44100. {
            // At the design clock each interpolation kernel selects its
            // center sample exactly. PrimeFIR always runs on this clock.
            for (bank, live) in self.live.iter().enumerate() {
                let (weights, tail) = self.current[live.clone()].as_chunks::<4>();
                let mut start = live.start;
                let sample = |index: usize| {
                    let age = if bank == 0 {
                        index
                    } else {
                        usize::from(PRIME[index - WIDTH])
                    };
                    history.frames[(write + age) & mask]
                };
                for w in weights {
                    for lane in 0..4 {
                        let [l, r] = sample(start + lane);
                        partial[lane][0] += l * w[lane];
                        partial[lane][1] += r * w[lane];
                    }
                    start += 4;
                }
                for (lane, &gain) in tail.iter().enumerate() {
                    let [l, r] = sample(start + lane);
                    partial[lane][0] += l * gain;
                    partial[lane][1] += r * gain;
                }
            }
        } else {
            for live in &self.live {
                let pairs = self.positions[live.clone()]
                    .iter()
                    .zip(&self.current[live.clone()]);
                for (i, (tap, &weight)) in pairs.enumerate() {
                    for (ch, x) in partial[i & 3].iter_mut().enumerate() {
                        *x += tap.read(|age| history.frames[(write + age) & mask][ch]) * weight;
                    }
                }
            }
        }
        let sum = std::array::from_fn(|i| {
            (partial[0][i] + partial[1][i]) + (partial[2][i] + partial[3][i])
        });
        (sum, history.frames[(write + self.latency) & mask])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batched_sinc_matches_direct_evaluation_across_both_sparse_tables() {
        let mut row = [0.; TAPS - 1];
        for offsets in [&PRIME, &UNPRIME] {
            for spacing in [Spacing::Uniform, Spacing::Sparse] {
                for index in 0..=128 {
                    let control = index as f32 / 128.;
                    let tuning = Tuning::new(TAPS, control, 192000. / 44100., spacing);
                    for freq in [tuning.frequency, tuning.frequency * 6.] {
                        sinc(&mut row, offsets, spacing, freq);
                        for (i, &tap) in row.iter().enumerate() {
                            let d = match spacing {
                                Spacing::Uniform => (i + 1) as f64,
                                Spacing::Sparse => f64::from(offsets[i + 1]),
                            };
                            let phase = freq * d;
                            assert!((tap - phase.sin() / phase).abs() < 2e-14, "{freq} {d}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn prime_switch_crossfades_two_running_responses_including_their_gains() {
        let mut effect = Moving::default();
        let mut a = Filter::new(&PRIME);
        let mut b = Filter::new(&PRIME);
        let even = a.tune(256, 0.55, 1., Spacing::Uniform);
        let sparse = b.tune(256, 0.55, 1., Spacing::Sparse);
        let gain = even.frequency().sqrt();
        for i in 0..3600 {
            let prime = (3200..3400).contains(&i);
            effect.tune_prime(256., 0.55, prime, 48000.);
            let input = [f64::from(i).sin(), (0.1 * f64::from(i)).cos()];
            let expected = |taps: &[f64], sparse: bool| {
                let mut sum = [0.; 2];
                for (k, &t) in taps.iter().enumerate().skip(1) {
                    let age = if sparse {
                        f64::from(PRIME[k])
                    } else {
                        k as f64
                    };
                    let tap = FractionalTap::new(age * (48000. / 44100.));
                    for (ch, y) in sum.iter_mut().enumerate() {
                        *y += t * tap.read(|j| {
                            let pos = f64::from(i) - j as f64;
                            if pos < 0. {
                                0.
                            } else if ch == 0 {
                                pos.sin()
                            } else {
                                (0.1 * pos).cos()
                            }
                        });
                    }
                }
                sum
            };
            let old = expected(even.taps, false);
            let new = expected(sparse.taps, true);
            let mix = if i < 3400 {
                (f64::from(i - 3199) / 96.).clamp(0., 1.)
            } else {
                (f64::from(3495 - i) / 96.).clamp(0., 1.)
            };
            let result = effect.process(input).0;
            for ch in 0..2 {
                let expected = gain * (old[ch] * 0.25 * (1. - mix) + new[ch] * 0.5 * mix);
                assert!(
                    (result[ch] - expected).abs() < 1e-12,
                    "frame {i} channel {ch}"
                );
            }
        }
    }

    #[test]
    fn integer_prime_history_preserves_lane_order_during_wrap_and_spacing_changes() {
        let mut full = Moving::<false>::default();
        let mut compact = Moving::<false>::design_rate();
        assert!(compact.filter.history.frames.len() < full.filter.history.frames.len());
        for i in 0..(PRIME_HISTORY * 2 + 97) {
            if i % 577 == 0 {
                let sparse = (i / 577) % 3 == 1;
                let length = if i % 2 == 0 { 256. } else { 172.998 };
                full.tune_prime(length, 0.61, sparse, 44100.);
                compact.tune_prime(length, 0.61, sparse, 44100.);
            }
            let input = [(i as f64 * 0.17).cos(), -(i as f64 * 0.37).sin()];
            assert_eq!(
                compact.process(input).0.map(f64::to_bits),
                full.process(input).0.map(f64::to_bits),
                "frame {i}"
            );
        }
    }

    #[test]
    fn grouped_silken_keeps_each_partial_sum_and_coefficient_step() {
        let mut scalar = Moving::<true>::default();
        for rate in [44100., 48000., 47952.048, 96000., 192000.] {
            let mut grouped = Moving::<true>::prepared(crate::Preparation::new(rate));
            let mut dynamic = Moving::<true>::default();
            scalar.reset();
            grouped.reset();
            for first in (0..2 * HISTORY + 128).step_by(4) {
                if first < 2048 || first % 512 == 0 {
                    let length = if first % 64 == 0 {
                        258.
                    } else {
                        (first % 239) as f64 + 2.99
                    };
                    let frequency = (first % 127) as f32 / 127.;
                    scalar.tune_silken(length, frequency, rate);
                    grouped.tune_silken(length, frequency, rate);
                    dynamic.tune_silken(length, frequency, rate);
                }
                let input: [Frame; 4] = std::array::from_fn(|i| {
                    let time = (first + i) as f64;
                    if first % 96 == 0 {
                        [0., -0.]
                    } else {
                        [(time * 0.34).sin(), (time * 0.376).cos()]
                    }
                });
                let expected = input.map(|x| scalar.process(x));
                let actual = grouped.process_four(input);
                let bits =
                    |(wet, dry): (Frame, Frame)| [wet.map(f64::to_bits), dry.map(f64::to_bits)];
                assert_eq!(
                    actual.map(bits),
                    expected.map(bits),
                    "rate {rate} frame {first}"
                );
                assert_eq!(dynamic.process_four(input).map(bits), expected.map(bits));
            }
        }
    }

    #[test]
    fn silken_keeps_the_relative_wet_alignment_and_fixed_dry_when_moving() {
        let mut effect = Moving::default();
        let mut direct = Filter::new(&UNPRIME);
        let fixed = direct.tune(WIDTH, 0.625, 1., Spacing::Sparse);
        let gain = (fixed.frequency() * 0.6180339887498949).sqrt();
        let delay = silken_latency(192000.) as usize;
        let center = f64::from(UNPRIME[fixed.tuning.center]);
        let taps: Vec<_> = UNPRIME[..WIDTH]
            .iter()
            .map(|v| {
                FractionalTap::new(
                    (f64::from(*v) - center + 1.) * (192000. / 44100.) + delay as f64 - 1.,
                )
            })
            .collect();
        let signal = |i: usize| [(i as f64 * 0.021).cos(), (i as f64 * 0.013).sin()];
        for i in 0usize..8192 {
            let input = signal(i);
            if i < 4096 {
                effect.tune_silken(998., 0.625, 192000.);
            } else {
                effect.tune_silken((i % 998) as f64, (i % 128) as f32 / 127., 192000.);
            }
            let (sum, dry) = effect.process(input);
            assert_eq!(dry, i.checked_sub(delay).map_or([0.; 2], signal));
            if i < 4096 {
                for (ch, actual) in sum.into_iter().enumerate() {
                    let expected: f64 = taps
                        .iter()
                        .zip(fixed.taps)
                        .skip(1)
                        .map(|(tap, w)| {
                            w * tap.read(|k| i.checked_sub(k).map_or(0., |j| signal(j)[ch]))
                        })
                        .sum();
                    assert!((actual - expected * gain).abs() < 1e-12);
                }
            }
        }
        effect.reset();
        effect.tune_silken(2., 0., 192000.);
        assert_eq!(effect.process([0.; 2]), ([0.; 2], [0.; 2]));
    }
}
