//! Slew the impulse response in sample coordinates. This also covers
//! changes of tap family, window length, trim and filter alignment.
use super::{Filter, Frame, PRIME, Spacing, TAPS, Tuning, UNPRIME};
use std::ops::Range;

const CAPACITY: usize = TAPS * 2;

// Every window center lies in the first half, including at full frequency.
pub const fn silken_latency(rate: f64) -> u32 {
    let taps = (256. * ((1. / 44100.) * rate) + 2.) as usize;
    let maximum = if taps > TAPS { TAPS } else { taps };
    UNPRIME[maximum / 2] as u32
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
    live: Range<usize>,
    next: Range<usize>,
    left: usize,
    latency: usize,
}

impl<const ALIGNED: bool> Default for Moving<ALIGNED> {
    fn default() -> Self {
        const {
            assert!(PRIME[TAPS - 1] < 8192);
            assert!((UNPRIME[TAPS - 1] as usize + UNPRIME[TAPS / 2] as usize) < CAPACITY);
        }
        Self {
            filter: Filter::new(if ALIGNED { &UNPRIME } else { &PRIME }),
            current: vec![0.; CAPACITY].into_boxed_slice(),
            target: vec![0.; CAPACITY].into_boxed_slice(),
            live: 0..0,
            next: 0..0,
            left: 0,
            latency: 0,
        }
    }
}

impl Moving<false> {
    pub fn tune_prime(&mut self, length: usize, freq: f32, prime: bool, rate: f64) {
        let spacing = if prime {
            Spacing::Sparse
        } else {
            Spacing::Uniform
        };
        let tuning = Tuning::new(length, freq, crate::math::scale(rate), spacing);
        self.tune(tuning, rate);
    }
}

impl Moving<true> {
    pub fn tune_silken(&mut self, length: usize, freq: f32, rate: f64) {
        self.latency = silken_latency(rate) as usize;
        let longest = (256. * crate::math::scale(rate) + 2.) as usize;
        let tuning = Tuning::new(
            length.min(longest),
            freq,
            crate::math::scale(rate),
            Spacing::Sparse,
        );
        self.tune(tuning, rate);
    }
}

impl<const ALIGNED: bool> Moving<ALIGNED> {
    pub fn reset(&mut self) {
        self.filter.reset();
        self.filter.tuning = None;
        self.left = 0;
    }

    fn tune(&mut self, tuning: Tuning, rate: f64) {
        let loaded = self.filter.tuning;
        if Some(tuning) == loaded {
            return;
        }
        self.filter.update_taps::<true>(tuning);
        self.filter.tuning = Some(tuning);

        self.target[self.next.clone()].fill(0.);
        let n = tuning.length;
        let taps = &self.filter.taps[1..n]; // upstream skips tap zero
        if ALIGNED {
            let gain = (tuning.frequency * 0.6180339887498949).sqrt();
            let pad = self.latency - usize::from(UNPRIME[tuning.center]);
            self.next = pad + usize::from(UNPRIME[1])..pad + usize::from(UNPRIME[n - 1]) + 1;
            for (&weight, offset) in taps.iter().zip(&UNPRIME[1..]) {
                self.target[pad + usize::from(*offset)] = weight * gain;
            }
        } else {
            let prime = tuning.spacing == Spacing::Sparse;
            let gain = tuning.frequency.sqrt() * if prime { 0.5 } else { 0.25 };
            let start = if prime { TAPS } else { 0 };
            self.next = start + 1..start + n;
            for (dest, &weight) in self.target[self.next.clone()].iter_mut().zip(taps) {
                *dest = weight * gain;
            }
        }
        if loaded.is_none() {
            self.current.fill(0.);
            self.current[self.next.clone()].copy_from_slice(&self.target[self.next.clone()]);
            self.live = self.next.clone();
        } else {
            self.live.start = self.live.start.min(self.next.start);
            self.live.end = self.live.end.max(self.next.end);
            self.left = ((rate * 0.002) as usize).max(1);
        }
    }

    fn advance(&mut self) {
        if self.left == 0 {
            return;
        }
        if self.left == 1 {
            self.current[self.live.clone()].copy_from_slice(&self.target[self.live.clone()]);
            self.live = self.next.clone();
        } else {
            let step = 1. / self.left as f64;
            for (value, &target) in self.current[self.live.clone()]
                .iter_mut()
                .zip(&self.target[self.live.clone()])
            {
                *value += (target - *value) * step;
                // Repeated edits can otherwise keep a retired tap decaying
                // indefinitely after changing families.
                if value.abs() < 1e-30 {
                    *value = 0.;
                }
            }
        }
        self.left -= 1;
    }

    pub fn process(&mut self, input: Frame) -> (Frame, Frame) {
        self.advance();
        let history = &mut self.filter.history;
        let mask = history.frames.len() - 1;
        let write = history.write;
        history.frames[write] = input;
        history.write = write.wrapping_sub(1) & mask;
        let mut sum = [0.; 2];
        let uniform_end = if ALIGNED {
            self.live.end
        } else {
            self.live.end.min(TAPS)
        };
        if self.live.start < uniform_end {
            let start = (write + self.live.start) & mask;
            let taps = &self.current[self.live.start..uniform_end];
            let count = taps.len().min(history.frames.len() - start);
            let mut partial = [[0.; 2]; 4];
            for (part, weights) in [
                (&history.frames[start..], &taps[..count]),
                (&history.frames[..], &taps[count..]),
            ] {
                for (i, (pair, &tap)) in part.iter().zip(weights).enumerate() {
                    partial[i & 3][0] += pair[0] * tap;
                    partial[i & 3][1] += pair[1] * tap;
                }
            }
            sum = std::array::from_fn(|i| {
                (partial[0][i] + partial[1][i]) + (partial[2][i] + partial[3][i])
            });
        }
        if !ALIGNED && self.live.end > TAPS {
            let a = self.live.start.saturating_sub(TAPS);
            let b = self.live.end - TAPS;
            for (&offset, &tap) in PRIME[a..b].iter().zip(&self.current[a + TAPS..]) {
                let pair = history.frames[(write + usize::from(offset)) & mask];
                sum[0] += pair[0] * tap;
                sum[1] += pair[1] * tap;
            }
        }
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
        let mut even = a.tune(384, 0.55, 48000. / 44100., Spacing::Uniform);
        let mut sparse = b.tune(384, 0.55, 48000. / 44100., Spacing::Sparse);
        let gain = even.frequency().sqrt();
        for i in 0..3600 {
            let prime = (3200..3400).contains(&i);
            effect.tune_prime(384, 0.55, prime, 48000.);
            let input = [f64::from(i).sin(), (0.1 * f64::from(i)).cos()];
            let old = even.process(input).0;
            let new = sparse.process(input).0;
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
    fn silken_keeps_the_relative_wet_alignment_and_fixed_dry_when_moving() {
        let mut effect = Moving::default();
        let mut direct = Filter::new(&UNPRIME);
        let mut fixed = direct.tune(998, 0.625, 192000. / 44100., Spacing::Sparse);
        let gain = (fixed.frequency() * 0.6180339887498949).sqrt();
        let delay = silken_latency(192000.) as usize;
        let pad = delay - usize::from(UNPRIME[fixed.tuning.center]);
        let mut wet = vec![[0.; 2]; pad];
        let signal = |i: usize| [(i as f64 * 0.021).cos(), (i as f64 * 0.013).sin()];
        for i in 0usize..8192 {
            let input = signal(i);
            wet.push(fixed.process(input).0);
            if i < 4096 {
                effect.tune_silken(998, 0.625, 192000.);
            } else {
                effect.tune_silken(i % 998, (i % 128) as f32 / 127., 192000.);
            }
            let (sum, dry) = effect.process(input);
            assert_eq!(dry, i.checked_sub(delay).map_or([0.; 2], signal));
            if i < 4096 {
                for (actual, expected) in sum.into_iter().zip(wet[i]) {
                    assert!((actual - expected * gain).abs() < 1e-12);
                }
            }
        }
        effect.reset();
        effect.tune_silken(2, 0., 192000.);
        assert_eq!(effect.process([0.; 2]), ([0.; 2], [0.; 2]));
    }
}
