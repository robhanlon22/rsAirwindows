//! Windowed sinc used by PrimeFIR and Silken.
mod automation;
pub use automation::{Moving, silken_latency};

use crate::shared::{Cache, Coefficients, Shared};
use std::sync::Arc;

type Frame = [f64; 2];
const TAPS: usize = 998;

/// Sparse offsets for PrimeFIR.
pub const PRIME: [u16; TAPS] = crate::taps::Positions::OddPrimes.starting_at(3);
/// Silken uses all positive positions between odd primes, including 1 and 2.
pub const UNPRIME: [u16; TAPS] = crate::taps::Positions::BetweenOddPrimes.starting_at(1);

/// All possible window lengths fit in just under 4 MiB. The first instance
/// builds the rows on the setup thread. Instances share them until the last
/// one goes away, including when a host unloads the plug-in.
#[derive(Debug)]
struct Windows(Coefficients);

impl Windows {
    fn shared(length: usize) -> Arc<Shared<Self>> {
        // The two processors design at most 258 taps. A caller using the
        // full public Filter API may still request up to 998.
        static DESIGN: Cache<Windows> = Cache::new();
        static FULL: Cache<Windows> = Cache::new();
        let shared = if length == TAPS { &FULL } else { &DESIGN };
        // Only Filter::new enters this section. Rendering and resetting
        // use the existing reference without locking or cloning the Arc.
        shared.acquire(|| {
            let mut samples = Vec::with_capacity(Self::start(length + 1));
            for length in 1..=length {
                samples.extend(
                    (0..length).map(|i| (i as f64 / length as f64 * std::f64::consts::PI).sin()),
                );
            }
            Self(samples.into())
        })
    }

    // Row n follows rows containing 1 + 2 + ... + (n - 1) samples.
    const fn start(length: usize) -> usize {
        length * (length - 1) / 2
    }

    fn row(&self, length: usize) -> &[f64] {
        &self.0[Self::start(length)..Self::start(length + 1)]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Spacing {
    Uniform,
    Sparse,
}

/// Storage is sized once for the larger of the sparse and uniform delays.
/// A window change must never reset or shorten the history.
#[derive(Debug)]
struct History {
    frames: Box<[Frame]>,
    write: usize,
}

impl History {
    fn new(capacity: usize) -> Self {
        let capacity = capacity.next_power_of_two();
        Self {
            frames: vec![[0.0; 2]; capacity].into_boxed_slice(),
            write: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Tuning {
    spacing: Spacing,
    frequency: f64,
    length: usize,
    center: usize,
}

impl Tuning {
    fn new(length: usize, control: f32, scale: f64, spacing: Spacing) -> Self {
        let length = length.clamp(2, TAPS);
        let freq = (f64::from(control).powf(2.0) * std::f64::consts::FRAC_PI_2).max(0.0001);
        // The window shifts with the unscaled control, even at higher rates.
        let center = (length as f64 * (freq.sin() * 0.5)) as usize;
        Self {
            spacing,
            frequency: freq / scale,
            length,
            center,
        }
    }
}

#[derive(Debug)]
pub struct Filter {
    offsets: &'static [u16; TAPS],
    windows: Arc<Shared<Windows>>,
    history: History,
    tuning: Option<Tuning>,
    lobes: Box<[f64]>,
    radius: usize,
    taps: Box<[f64]>,
}

impl Filter {
    /// Build the shared window table and reserve the full delay on the setup thread.
    ///
    /// # Panics
    ///
    /// Panics if any offset is zero.
    pub fn new(offsets: &'static [u16; TAPS]) -> Self {
        assert!(!offsets.contains(&0));
        let longest = offsets.iter().copied().max().unwrap_or_default();
        Self::with_capacity(offsets, TAPS, (usize::from(longest) + 1).max(TAPS))
    }

    fn with_capacity(offsets: &'static [u16; TAPS], length: usize, history: usize) -> Self {
        Self {
            offsets,
            windows: Windows::shared(length),
            history: History::new(history),
            tuning: None,
            lobes: vec![0.0; length].into_boxed_slice(),
            radius: 0,
            taps: vec![0.0; length].into_boxed_slice(),
        }
    }

    pub fn reset(&mut self) {
        self.history.frames.fill([0.0; 2]);
        self.history.write = 0;
    }

    /// Prepare the taps once for the block. Retuning keeps earlier input frames.
    pub fn tune(
        &mut self,
        length: usize,
        control: f32,
        scale: f64,
        spacing: Spacing,
    ) -> Response<'_> {
        let tuning = Tuning::new(length, control, scale, spacing);
        if self.tuning != Some(tuning) {
            self.update_taps::<false>(tuning);
            self.tuning = Some(tuning);
        }
        Response {
            tuning,
            taps: &self.taps[..tuning.length],
            offsets: self.offsets,
            history: &mut self.history,
        }
    }

    fn update_taps<const BATCH: bool>(&mut self, tuning: Tuning) {
        let Tuning {
            center,
            frequency,
            length,
            spacing,
        } = tuning;
        // Changing only the window can extend the previous set of lobes.
        if self
            .tuning
            .is_none_or(|old| old.frequency != frequency || old.spacing != spacing)
        {
            self.radius = 0;
        }
        // Sinc is even. Both sides share one evaluation per distance.
        let radius = center.max(length - 1 - center);
        if BATCH && radius > self.radius + 64 {
            automation::sinc(
                &mut self.lobes[1..=radius],
                self.offsets,
                spacing,
                frequency,
            );
        } else {
            for d in self.radius + 1..=radius {
                let phase = match spacing {
                    Spacing::Uniform => d as f64,
                    Spacing::Sparse => f64::from(self.offsets[d]),
                } * frequency;
                self.lobes[d] = phase.sin() / phase;
            }
        }
        self.radius = self.radius.max(radius);
        let window = self.windows.row(length);
        let taps = &mut self.taps[..length];
        // The two sides read the same lobes in opposite directions.
        let (before, after) = taps.split_at_mut(center);
        let reversed = self.lobes[1..=center].iter().rev();
        for ((tap, weight), sinc) in before.iter_mut().zip(window).zip(reversed) {
            *tap = sinc * weight;
        }
        after[0] = 1.0;
        let tail = after[1..].iter_mut().zip(&window[center + 1..]);
        for ((tap, weight), sinc) in tail.zip(&self.lobes[1..]) {
            *tap = sinc * weight;
        }
    }
}

/// Silken's original FIR window grows at the project rate. The dry
/// sample is the center of that window, not a fixed maximum delay.
/// Smooth the sparse wet and dry coefficients in their actual tap
/// coordinates so tuning changes retain the live history.
#[derive(Debug)]
pub struct NativeSilken {
    filter: Filter,
    current: Box<[[f64; 2]]>,
    target: Box<[[f64; 2]]>,
    tuning: Option<Tuning>,
    live: usize,
    next: usize,
    remaining: usize,
}

impl Default for NativeSilken {
    fn default() -> Self {
        Self {
            filter: Filter::new(&UNPRIME),
            current: vec![[0.; 2]; TAPS].into_boxed_slice(),
            target: vec![[0.; 2]; TAPS].into_boxed_slice(),
            tuning: None,
            live: 0,
            next: 0,
            remaining: 0,
        }
    }
}

impl NativeSilken {
    pub fn reset(&mut self) {
        self.filter.reset();
        self.tuning = None;
        self.live = 0;
        self.next = 0;
        self.remaining = 0;
        self.current.fill([0.; 2]);
        self.target.fill([0.; 2]);
    }

    pub fn tune(&mut self, window: f32, control: f32, rate: f64) {
        let scale = rate / 44100.;
        let length = (f64::from(window * window) * 256. * scale + 2.) as usize;
        let tuning = Tuning::new(length, control, scale, Spacing::Sparse);
        let previous = self.tuning.replace(tuning);
        if previous == self.tuning {
            return;
        }
        self.target[..self.next].fill([0.; 2]);
        self.filter.update_taps::<true>(tuning);
        self.filter.tuning = Some(tuning);
        let gain = (tuning.frequency * 0.6180339887498949).sqrt();
        for (out, &tap) in self.target[1..tuning.length]
            .iter_mut()
            .zip(&self.filter.taps[1..tuning.length])
        {
            out[0] = tap * gain;
        }
        self.target[tuning.center][1] = 1.;
        self.next = tuning.length;
        if previous.is_none() {
            self.current[..self.next].copy_from_slice(&self.target[..self.next]);
            self.live = self.next;
        } else {
            self.live = self.live.max(self.next);
            self.remaining = ((rate * 0.002) as usize).max(1);
        }
    }

    pub fn process(&mut self, input: Frame) -> (Frame, Frame) {
        let history = &mut self.filter.history;
        let mask = history.frames.len() - 1;
        let write = history.write;
        history.frames[write] = input;
        history.write = write.wrapping_sub(1) & mask;
        if self.remaining > 0 {
            if self.remaining == 1 {
                self.current[..self.live].copy_from_slice(&self.target[..self.live]);
                self.live = self.next;
            } else {
                let step = 1. / self.remaining as f64;
                for (current, target) in self.current[..self.live]
                    .iter_mut()
                    .zip(&self.target[..self.live])
                {
                    for i in 0..2 {
                        current[i] += (target[i] - current[i]) * step;
                        if current[i].abs() < 1e-30 {
                            current[i] = 0.;
                        }
                    }
                }
            }
            self.remaining -= 1;
        }
        let mut wet = [0.; 2];
        let mut dry = [0.; 2];
        for (&offset, &[w, d]) in UNPRIME.iter().zip(&self.current[..self.live]) {
            let x = history.frames[(write + usize::from(offset)) & mask];
            for i in 0..2 {
                wet[i] += x[i] * w;
                dry[i] += x[i] * d;
            }
        }
        (wet, dry)
    }
}

#[test]
fn native_silken_fades_the_actual_dry_tap_on_retune() {
    let rate = 48_000.;
    let scale = rate / 44_100.;
    let delay = |window: f32, frequency| {
        let length = (f64::from(window * window) * 256. * scale + 2.) as usize;
        let tuning = Tuning::new(length, frequency, scale, Spacing::Sparse);
        usize::from(UNPRIME[tuning.center])
    };
    let first = delay(0.5, 0.5);
    let second = delay(0.8, 0.7);
    assert_ne!(first, second);
    let signal = |n: usize| [(n as f64 * 0.031).sin(), (n as f64 * 0.057).cos()];
    let mut filter = NativeSilken::default();
    filter.tune(0.5, 0.5, rate);
    for i in 0..2048 {
        filter.process(signal(i));
    }
    filter.tune(0.8, 0.7, rate);
    for i in 2048..2200 {
        let (wet, dry) = filter.process(signal(i));
        let blend = ((i - 2048 + 1) as f64 / (rate * 0.002)).min(1.);
        let a = signal(i - first);
        let b = signal(i - second);
        for ch in 0..2 {
            let expected = a[ch] + (b[ch] - a[ch]) * blend;
            assert!((dry[ch] - expected).abs() < 1e-12);
            assert!(wet[ch].is_finite());
        }
    }
}

/// A block uses one frequency, alignment and set of coefficients.
#[derive(Debug)]
#[must_use]
pub struct Response<'a> {
    tuning: Tuning,
    offsets: &'static [u16; TAPS],
    taps: &'a [f64],
    history: &'a mut History,
}

impl Response<'_> {
    /// Scaled frequency for the plug-in's output compensation.
    pub const fn frequency(&self) -> f64 {
        self.tuning.frequency
    }

    /// Both effects skip tap zero. Return the filtered pair and the dry
    /// sample at the window center, which Silken mixes back after filtering.
    pub fn process(&mut self, input: Frame) -> (Frame, Frame) {
        let write = self.history.write;
        let mask = self.history.frames.len() - 1;
        self.history.frames[write] = input;
        self.history.write = write.wrapping_sub(1) & mask;
        let read = |i| {
            let delay = match self.tuning.spacing {
                Spacing::Uniform => i,
                Spacing::Sparse => usize::from(self.offsets[i]),
            };
            self.history.frames[(write + delay) & mask]
        };
        let mut sum = [0.0; 2];
        for (i, tap) in self.taps.iter().enumerate().skip(1) {
            let [left, right] = read(i);
            sum[0] += left * tap;
            sum[1] += right * tap;
        }
        (sum, read(self.tuning.center))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retuning_reproduces_the_direct_window_at_every_tap() {
        const OFFSETS: [u16; TAPS] = {
            let mut offsets = [1; TAPS];
            let mut i = 0;
            while i < TAPS {
                offsets[i] = (1 + i * 7) as u16;
                i += 1;
            }
            offsets
        };
        let mut filter = Filter::new(&OFFSETS);
        for spacing in [Spacing::Sparse, Spacing::Uniform] {
            for (length, control, scale) in [
                (2, 0.0, 1.0),
                (3, 1.0, 1.0),
                (998, 1.0, 4.0),
                (998, 0.3, 4.0),
                (2, 0.3, 4.0),
                (773, 0.3, 4.0),
                (773, 0.3, 1.0),
                (998, 0.0, 1.0),
                (998, 1.0, 4.0),
            ] {
                let block = filter.tune(length, control, scale, spacing);
                let frequency = block.frequency();
                for (i, &tap) in block.taps.iter().enumerate() {
                    let center = block.tuning.center;
                    let expected = if i == center {
                        1.0
                    } else {
                        let phase = match spacing {
                            Spacing::Uniform => i as f64 - center as f64,
                            Spacing::Sparse => f64::from(OFFSETS[i.abs_diff(center)]),
                        } * frequency;
                        phase.sin() / phase
                            * (i as f64 / length as f64 * std::f64::consts::PI).sin()
                    };
                    assert_eq!(tap.to_bits(), expected.to_bits(), "tap {i} of {length}");
                }
            }
        }
    }

    #[test]
    fn instances_share_only_the_immutable_windows() {
        let mut a = Filter::new(&[1; TAPS]);
        let mut b = Filter::new(&[2; TAPS]);
        assert!(Arc::ptr_eq(&a.windows, &b.windows));
        for length in 2..=TAPS {
            let row = a.windows.row(length);
            assert_eq!(row.len(), length);
            for (i, &sample) in row.iter().enumerate() {
                let expected = (i as f64 / length as f64 * std::f64::consts::PI).sin();
                assert_eq!(sample.to_bits(), expected.to_bits());
            }
        }
        let mut first = a.tune(2, 1.0, 1.0, Spacing::Uniform);
        let mut other = b.tune(2, 1.0, 1.0, Spacing::Uniform);
        first.process([1.0, -1.0]);
        assert_eq!(other.process([0.0; 2]).0, [0.0; 2]);
        assert_eq!(first.process([0.0; 2]).0, [1.0, -1.0]);
    }

    #[test]
    fn the_farthest_tap_survives_wrap_and_retuning_until_reset() {
        // The delay is exactly one less than a power of two. It must
        // still be available after several wraps with a smaller window.
        let mut filter = Filter::new(&[2047; TAPS]);
        let mut block = filter.tune(2, 1.0, 1.0, Spacing::Uniform);
        for _ in 0..4095 {
            block.process([0.0; 2]);
        }
        block.process([1.0, -1.0]);
        for _ in 1..2047 {
            block.process([0.0; 2]);
        }
        let mut block = filter.tune(2, 1.0, 1.0, Spacing::Sparse);
        assert_eq!(block.process([2.0; 2]), ([1.0, -1.0], [1.0, -1.0]));
        filter.reset();
        let mut block = filter.tune(2, 1.0, 1.0, Spacing::Sparse);
        for _ in 0..2048 {
            assert_eq!(block.process([0.0; 2]), ([0.0; 2], [0.0; 2]));
        }
    }
}
