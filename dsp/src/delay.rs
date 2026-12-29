//! Multi-tap histories, sample compensation and backward-moving delay transports.

pub mod emphasis;
mod grid;
pub(crate) mod phase;
pub use phase::PhaseDelay;
mod window;
pub use window::{
    AudioGrid, AudioTap, DelayGrid, DelayTap, Fir, MidPeak, TapBank, Weights, Window,
};
mod interval;
pub use interval::Interval;
mod history;
pub mod modulation;
pub mod transport;

pub use grid::{FractionalTap, Hull, HullTaps, TapHistory};
pub use history::{History, Recording};

use crate::{noise, ramp};

// SampleUndelay calibrates its advance and fine offset to this clock.
pub const ALIGNMENT_HZ: f64 = 44_100.;
// The longest compensated read at 192 kHz needs three frames of
// support on either side. Hosts below 70 kHz use twelve but read
// fewer than 7200 frames back, including both sides.
const CAPACITY: usize = (4511usize * 192000).div_ceil(44100) + 6;

/// Include the far support of a fractional tap in the reported tail.
pub fn alignment_tail(rate: f64, fine: u32) -> u32 {
    alignment_end(rate, fine, 0.)
}

fn alignment_end(rate: f64, fine: u32, shift: f64) -> u32 {
    let end = f64::from(4410 + fine + 1) * rate / ALIGNMENT_HZ + shift;
    end as u32 + DelayGrid::support(rate) as u32
}

/// SampleUndelay can advance by 50 ms. At integral host durations the
/// most advanced tap is the current input. Otherwise center the fractional
/// fit on recorded data and add the same offset to both wet read heads.
struct Advance {
    rate: f64,
    latency: u32,
    shift: f64,
}

impl Advance {
    fn new(rate: f64) -> Self {
        let exact = rate / 20.;
        let nearest = exact.round();
        // A host converting between clocks may represent an integral
        // duration a few ulps off. Snap the projection as well as the PDC.
        if (exact - nearest).abs() <= 4. * f64::EPSILON * exact {
            return Self {
                rate: nearest * 20.,
                latency: nearest as u32,
                shift: 0.,
            };
        }
        let latency = exact.ceil() as u32 + DelayGrid::support(rate) as u32;
        Self {
            rate,
            latency,
            shift: f64::from(latency) - exact,
        }
    }
}

pub fn advance_latency(rate: f64) -> u32 {
    Advance::new(rate).latency
}

pub fn advance_tail(rate: f64) -> u32 {
    let advance = Advance::new(rate);
    alignment_end(advance.rate, 100, advance.shift)
}

#[derive(Debug, Default)]
pub struct Tap {
    position: usize,
    grid: DelayGrid,
    fraction: f64,
    wet: f64,
    dry_delay: usize,
}

impl Tap {
    pub fn new(samples: f64, fraction: f64, wet: f64) -> Self {
        Self::aligned(samples, fraction, wet, ALIGNMENT_HZ)
    }

    /// Keep whole-sample edits and fractional blends on the original
    /// grid. Project both read heads onto the host timeline separately.
    pub fn aligned(samples: f64, fraction: f64, wet: f64, rate: f64) -> Self {
        let mut tap = Self::default();
        tap.tune(samples, fraction, wet, rate, 0);
        tap
    }

    /// An address edit changes the read position, not the host
    /// frequency basis. Preserve that basis between short callbacks.
    pub fn tune(&mut self, samples: f64, fraction: f64, wet: f64, rate: f64, dry_delay: u32) {
        self.position = (samples as usize).min(4510);
        self.grid.retune(rate);
        self.grid.lag = 0.;
        self.fraction = fraction;
        self.wet = wet;
        self.dry_delay = (dry_delay as usize).min(CAPACITY - 1);
    }

    /// SampleDelay counts actual host frames. Use the unity grid and
    /// reserve the next slot for the fractional blend at maximum delay.
    pub fn tune_native(&mut self, samples: f64, fraction: f64, wet: f64) {
        self.tune(samples, fraction, wet, ALIGNMENT_HZ, 0);
        self.position = (samples as usize).min(CAPACITY - 2);
    }

    /// Place the 2205-tick zero setting at the exact host compensation.
    pub fn tune_advance(&mut self, samples: f64, fraction: f64, wet: f64, rate: f64) {
        let advance = Advance::new(rate);
        self.tune(samples, fraction, wet, advance.rate, advance.latency);
        self.grid.lag = advance.shift;
    }

    /// Read the two neighboring design samples at their physical ages.
    pub fn read(&self, at: impl Fn(usize) -> f64 + Copy) -> f64 {
        TapBank::default().linear(&self.grid, self.position, self.fraction, at)
    }

    /// Delay the unprocessed signal by the latency reported to the
    /// host. The wet tap can then lead or lag this reference.
    #[must_use]
    pub fn with_dry_delay(mut self, frames: u32) -> Self {
        self.dry_delay = (frames as usize).min(CAPACITY - 1);
        self
    }
}

#[derive(Debug)]
pub struct Line {
    history: History<f64, CAPACITY>,
    taps: ramp::Crossfade<usize>,
    banks: [TapBank<1, 2>; 2],
    controls: ramp::Gains<2>,
    seed: u32,
}

impl Line {
    pub fn new(seed: u32) -> Self {
        Self {
            history: History::default(),
            taps: Default::default(),
            banks: Default::default(),
            controls: Default::default(),
            seed,
        }
    }

    pub fn reset(&mut self, seed: u32) {
        self.history.reset();
        self.taps = Default::default();
        self.controls = Default::default();
        self.seed = seed;
    }

    pub fn process(&mut self, sample: f64, tap: &Tap, precision: crate::Precision) -> f64 {
        self.process_at(sample, tap, 44100., precision)
    }

    /// A time edit blends two stationary reads of the same history.
    /// Keep writing once per sample. Moving the write position or
    /// slewing the address would pitch-shift the recorded signal.
    pub fn process_at(
        &mut self,
        sample: f64,
        tap: &Tap,
        rate: f64,
        precision: crate::Precision,
    ) -> f64 {
        self.history.push(noise::denormal(sample, self.seed));
        let [fraction, wet] = self.controls.follow([tap.fraction, tap.wet], rate);
        let (a, b, mix) = self.taps.advance(tap.position, rate);
        let at = |i| self.history.at(i);
        let mut delayed = self.banks[0].linear(&tap.grid, a, fraction, at);
        if a != b {
            delayed = delayed * (1. - mix) + self.banks[1].linear(&tap.grid, b, fraction, at) * mix;
        }
        let mut output = delayed * wet + self.history.at(tap.dry_delay) * (1. - wet.abs());
        noise::xorshift(&mut self.seed);
        if precision.is_single() {
            noise::dither(&mut output, self.seed, 5.5e-36);
        }
        output
    }
}

/// Move back by at most one revolution. A negative fraction smaller than
/// half an ulp at the far end can round up to the period, one past the
/// last address. It still belongs to the final slot.
#[inline]
pub fn behind(position: f64, distance: f64, length: usize) -> f64 {
    let next = position - distance;
    if next < 0.0 {
        let period = length as f64;
        (next + period).min(period.next_down())
    } else {
        next
    }
}

/// Return each crossed slot, starting at the old head and excluding the
/// new head. When the ring shrinks the old position walks down to zero
/// before the new length takes effect. Iteration has a fixed upper bound.
#[inline]
pub fn retreat(
    position: &mut f64,
    speed: f64,
    length: usize,
) -> impl ExactSizeIterator<Item = usize> + use<> {
    debug_assert!(speed > 0.0 && speed <= length as f64);
    let wraps = *position < speed;
    let start = *position as usize;
    *position = behind(*position, speed, length);
    let end = *position as usize;
    let crossed = if wraps {
        start + (length - end)
    } else {
        start - end
    };
    (0..crossed).map(move |offset| {
        if offset <= start {
            start - offset
        } else {
            start + length - offset
        }
    })
}

/// A recording sized for a fixed host rate. MAX covers the longest tap
/// and filter support at 192 kHz. A fixed activation reserves a proportional
/// duration plus interpolation support. A changing-rate host retains MAX.
#[derive(Debug)]
pub struct PreparedHistory<T, const MAX: usize> {
    data: Box<[T]>,
    index: usize,
    filled: usize,
}
impl<T: Copy + Default, const MAX: usize> Default for PreparedHistory<T, MAX> {
    fn default() -> Self {
        Self::prepared(Default::default())
    }
}
impl<T: Copy + Default, const MAX: usize> PreparedHistory<T, MAX> {
    pub fn prepared(clock: crate::Preparation) -> Self {
        let hz = clock.rate().map_or(0, |rate| rate.ceil() as usize);
        let capacity = if hz == 0 {
            MAX
        } else {
            MAX.min((MAX as u64 * hz as u64).div_ceil(192000) as usize + 64)
        };
        Self {
            data: vec![T::default(); capacity].into_boxed_slice(),
            index: 0,
            filled: 0,
        }
    }
}
impl<T: Copy + Default, const MAX: usize> PreparedHistory<T, MAX> {
    #[cfg(test)]
    pub(crate) fn allocation(&self) -> *const T {
        self.data.as_ptr()
    }

    pub fn reset(&mut self) {
        self.filled = 0;
    }
    #[inline]
    pub fn push(&mut self, v: T) {
        self.index = self.index.checked_sub(1).unwrap_or(self.data.len() - 1);
        self.data[self.index] = v;
        self.filled = (self.filled + 1).min(self.data.len());
    }
    #[inline]
    pub fn at(&self, delay: usize) -> T {
        assert!(
            delay < self.data.len(),
            "tap {} exceeds prepared history {}",
            delay,
            self.data.len()
        );
        if delay >= self.filled {
            return T::default();
        }
        let index = self.index + delay;
        self.data[if index >= self.data.len() {
            index - self.data.len()
        } else {
            index
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::retreat;

    #[test]
    fn a_fraction_smaller_than_a_wrap_ulp_still_writes_both_crossed_slots() {
        let mut position = 1.0;
        let slots: Vec<_> = retreat(&mut position, 1.0 + 1.25e-12, 88200).collect();
        assert_eq!(slots, [1, 0]);
        assert_eq!(position as usize, 88199);
    }

    #[test]
    fn shorter_active_lengths_keep_pending_slots_then_wrap() {
        let mut position = 6.5;
        assert!(retreat(&mut position, 2.0, 5).eq([6, 5]));
        assert!(retreat(&mut position, 4.75, 5).eq([4, 3, 2, 1, 0]));
        assert_eq!(position, 4.75);
    }
}
