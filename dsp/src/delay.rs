//! Multi-tap histories, sample compensation and backward-moving delay transports.

pub mod emphasis;
mod grid;
mod window;
pub use window::{AudioGrid, AudioTap, Fir, MidPeak, TapBank, Weights, Window};
mod interval;
pub use interval::Interval;
mod history;
pub mod modulation;
pub mod transport;

pub use grid::{FractionalTap, Hull, HullTaps, TapHistory};
pub use history::{History, Recording};

use crate::{noise, ramp};

// The fine and fractional controls retain the duration of one frame
// on the original 44.1 kHz calibration, even at 192 kHz.
pub const ALIGNMENT_HZ: f64 = 44_100.;
const CAPACITY: usize = (4511usize * 192000).div_ceil(44100) + 3;

/// Include the far support of a fractional tap in the reported tail.
pub fn alignment_tail(rate: f64, fine: u32) -> u32 {
    let end = f64::from(4410 + fine + 1) * rate / ALIGNMENT_HZ;
    end as u32 + if rate % ALIGNMENT_HZ == 0. { 0 } else { 2 }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Position {
    near: Option<FractionalTap>,
    far: FractionalTap,
}

impl Position {
    fn new(index: usize, scale: f64) -> Self {
        let tap = |i: usize| FractionalTap::new((i as f64 * scale).min((CAPACITY - 3) as f64));
        Self {
            near: (index != 0).then(|| tap(index)),
            far: tap(index + 1),
        }
    }

    fn read(self, read: impl Fn(usize) -> f64 + Copy, blend: f64) -> f64 {
        let a = self.near.map_or_else(|| read(0), |tap| tap.read(read));
        a * (1. - blend) + self.far.read(read) * blend
    }
}

#[derive(Debug)]
pub struct Tap {
    position: Position,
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
        let offset = (samples as usize).min(CAPACITY - 4);
        Self {
            position: Position::new(offset, rate / ALIGNMENT_HZ),
            fraction,
            wet,
            dry_delay: 0,
        }
    }

    /// Read the two neighboring design samples at their physical ages.
    pub fn read(&self, at: impl Fn(usize) -> f64 + Copy) -> f64 {
        self.position.read(at, self.fraction)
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
    taps: ramp::Crossfade<Position>,
    controls: ramp::Controls<2>,
    seed: u32,
}

impl Line {
    pub fn new(seed: u32) -> Self {
        Self {
            history: History::default(),
            taps: Default::default(),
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
        let read = |at: Position| at.read(|i| self.history.at(i), fraction);
        let mut delayed = read(a);
        if a != b {
            delayed = delayed * (1. - mix) + read(b) * mix;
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
