//! Chris specifies ClipOnly2’s window as one sample at 44.1 kHz.
//! Each phase needs its own pending sample AND its own clipping flags.
//! For fractional periods, run the two adjacent spacings and align both
//! outputs before blending. This preserves the exact delayed signal for
//! every unmodified sample, even at the host Nyquist frequency.
use super::{ClipOnly2, Precision};

/// One time step on each of up to five interleaved phases at 192 kHz.
#[derive(Debug, Clone, Copy)]
struct Phases<T, const N: usize> {
    states: [T; N],
    cursor: usize,
}

impl<T: Default, const N: usize> Default for Phases<T, N> {
    fn default() -> Self {
        Self {
            states: std::array::from_fn(|_| T::default()),
            cursor: 0,
        }
    }
}

impl<T, const N: usize> Phases<T, N> {
    #[inline]
    fn next(&mut self, spacing: usize) -> &mut T {
        let slot = self.cursor;
        self.cursor = if slot + 1 == spacing { 0 } else { slot + 1 };
        &mut self.states[slot]
    }
}

/// Whole host frames needed to see one design tick ahead.
pub fn lookahead_latency(rate: f64) -> u32 {
    (rate / 44100.).ceil().clamp(1., 5.) as u32
}

/// A native-bandwidth clipper can emit either the current frame
/// (LOOKAHEAD = false) or the previous design frame. Advance external
/// noise once per host frame.
#[derive(Debug, Clone, Copy)]
pub struct Timed<T, const CHANNELS: usize = 1, const LOOKAHEAD: bool = true> {
    long: Phases<T, 5>,
    short: Phases<T, 4>,
    delayed: [f64; CHANNELS],
    spacing: usize,
    weight: f64,
    rate: f64,
}

impl<T: Default, const CHANNELS: usize, const LOOKAHEAD: bool> Default
    for Timed<T, CHANNELS, LOOKAHEAD>
{
    fn default() -> Self {
        Self {
            long: Phases::default(),
            short: Phases::default(),
            delayed: [0.; CHANNELS],
            spacing: 1,
            weight: 0.,
            rate: 44100.,
        }
    }
}

impl<T: Default, const CHANNELS: usize, const LOOKAHEAD: bool> Timed<T, CHANNELS, LOOKAHEAD> {
    /// The farther neighbor has to arrive before we can resolve both
    /// edges. The dry path therefore uses this exact whole-frame delay.
    pub fn latency(rate: f64) -> u32 {
        if LOOKAHEAD {
            lookahead_latency(rate)
        } else {
            0
        }
    }

    pub fn prepare(&mut self, rate: f64) {
        if rate != self.rate {
            let period = if rate.is_finite() {
                (rate / 44100.).clamp(1., 5.)
            } else {
                1.
            };
            *self = Self {
                spacing: period.ceil() as usize,
                weight: period.ceil() - period,
                rate,
                ..Self::default()
            };
        }
    }

    /// Read feedback from the preceding design step of each active
    /// phase. Output alignment happens later, after processing this step.
    #[inline]
    pub fn previous(&self, read: impl Fn(&T) -> f64) -> f64 {
        let long = read(&self.long.states[self.long.cursor]);
        if self.weight == 0. {
            return long;
        }
        let short = read(&self.short.states[self.short.cursor]);
        if long == short {
            long
        } else {
            long + (short - long) * self.weight
        }
    }

    #[inline]
    pub fn process_frame(&mut self, step: impl Fn(&mut T) -> [f64; CHANNELS]) -> [f64; CHANNELS] {
        let long = step(self.long.next(self.spacing));
        if self.weight == 0. {
            return long;
        }
        let short = step(self.short.next(self.spacing - 1));
        let aligned = if LOOKAHEAD {
            std::mem::replace(&mut self.delayed, short)
        } else {
            short
        };
        std::array::from_fn(|i| {
            let x = long[i];
            if x == aligned[i] {
                x
            } else {
                x + (aligned[i] - x) * self.weight
            }
        })
    }
}

pub type TimedClipOnly2 = Timed<ClipOnly2>;

impl TimedClipOnly2 {
    #[inline]
    pub fn process(&mut self, input: f64) -> f64 {
        self.process_at_precision(input, Precision::Double)
    }

    #[inline]
    pub fn process_at_precision(&mut self, input: f64, precision: Precision) -> f64 {
        self.process_frame(|clip| [clip.process_at_precision(input, precision)])[0]
    }
}
