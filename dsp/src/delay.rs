//! Sample compensation and backward-moving delay transports.

pub mod transport;

use crate::noise;

// Longest setting at 192 kHz is 100 ms plus 100 samples. Keep both interpolation
// points even at the upper limit. The old 16,380-sample cap clipped the dial.
const CAPACITY: usize = 19_200 + 100 + 2;

#[derive(Debug)]
pub struct Tap {
    offset: usize,
    fraction: f64,
    wet: f64,
    dry: f64,
}

impl Tap {
    pub fn new(samples: f64, fraction: f64, wet: f64) -> Self {
        Self {
            offset: (samples.floor() as usize).min(CAPACITY - 2),
            fraction,
            wet,
            dry: 1.0 - wet.abs(),
        }
    }
}

#[derive(Debug)]
pub struct Line {
    history: Box<[f64]>,
    write: usize,
    seed: u32,
}

impl Line {
    pub fn new(seed: u32) -> Self {
        Self {
            history: vec![0.0; CAPACITY].into_boxed_slice(),
            write: 0,
            seed,
        }
    }

    pub fn reset(&mut self, seed: u32) {
        self.history.fill(0.0);
        self.write = 0;
        self.seed = seed;
    }

    pub fn process(&mut self, sample: f64, tap: &Tap, precision: crate::Precision) -> f64 {
        let input = noise::denormal(sample, self.seed);
        self.history[self.write] = input;
        let index = (self.write + CAPACITY - tap.offset) % CAPACITY;
        let older = (index + CAPACITY - 1) % CAPACITY;
        let delayed =
            self.history[index] * (1.0 - tap.fraction) + self.history[older] * tap.fraction;
        self.write = (self.write + 1) % CAPACITY;
        let mut output = delayed * tap.wet + input * tap.dry;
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
) -> impl Iterator<Item = usize> + use<> {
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
