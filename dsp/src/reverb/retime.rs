//! Delay heads for the 44.1 kHz rooms. A moving read head and a
//! deliberately resized recording loop have different history semantics.
use super::StereoDelay;
use crate::{math, ramp::Crossfade, resample::WetClock};

type Frame = [f64; 2];

#[derive(Debug)]
pub struct RoomTap {
    line: StereoDelay,
    mode: Mode,
}

#[derive(Debug)]
enum Mode {
    Moving {
        fade: Crossfade<usize>,
        written: usize,
    },
    Recall(Splice),
}

impl RoomTap {
    pub fn new(maximum: usize) -> Self {
        Self {
            line: StereoDelay::new(maximum),
            mode: Mode::Moving {
                fade: Default::default(),
                written: 0,
            },
        }
    }

    /// Chamber2 intentionally plays abandoned slots when its loop grows.
    pub fn recall(maximum: usize) -> Self {
        Self {
            line: StereoDelay::new(maximum),
            mode: Mode::Recall(Splice::new(maximum)),
        }
    }

    pub fn reset(&mut self) {
        match &mut self.mode {
            Mode::Moving { fade, written } => {
                self.line.rewind();
                *written = 0;
                *fade = Default::default();
            }
            Mode::Recall(splice) => {
                self.line.reset();
                splice.reset();
            }
        }
    }

    #[inline]
    pub fn push(&mut self, input: Frame, delay: usize) -> Frame {
        let line = &mut self.line;
        match &mut self.mode {
            Mode::Moving { fade, written } => {
                // Keep one continuous recording of the last maximum delay.
                // Both heads read it, so increasing Size cannot reopen an
                // abandoned part of a former lap.
                let write = line.write;
                let span = line.samples.len();
                line.samples[write] = input;
                line.write = line.next(span - 1);
                // Even a half-second predelay resets in constant time.
                // At age zero the current write is already visible.
                *written = (*written + 1).min(span);
                fade.render(delay, WetClock::BASE, |d| {
                    if d >= *written {
                        return [0.; 2];
                    }
                    let index = if write >= d {
                        write - d
                    } else {
                        write + span - d
                    };
                    line.samples[index]
                })
            }
            Mode::Recall(splice) => splice.push(line, input, delay),
        }
    }
}

// Chamber2 deliberately plays earlier laps. Mark each place where a
// recording was cut short. A new read can cross more than one such cut,
// long after the knob has stopped moving. Remembering only the previous
// loop length misses these later splices.
#[derive(Debug)]
struct Splice {
    cut: Box<[u64]>,
    wrap: Option<usize>,
    previous: Frame,
    origin: Frame,
    blend: f64,
}

impl Splice {
    fn new(maximum: usize) -> Self {
        Self {
            cut: vec![0; (maximum + 1).div_ceil(64)].into_boxed_slice(),
            wrap: None,
            previous: [0.; 2],
            origin: [0.; 2],
            blend: 1.,
        }
    }

    fn reset(&mut self) {
        self.cut.fill(0);
        self.wrap = None;
        self.previous = [0.; 2];
        self.origin = [0.; 2];
        self.blend = 1.;
    }

    fn push(&mut self, line: &mut StereoDelay, input: Frame, request: usize) -> Frame {
        let write = line.write;
        let mut output = line.push(input, request);
        self.cut[write / 64] &= !(1 << (write % 64));
        let split = if line.write == 0 {
            let next = write + 1;
            if next < line.samples.len() {
                self.cut[next / 64] |= 1 << (next % 64);
            }
            // The last wrap tells us which slot immediately preceded
            // the contents of slot zero in the original recording.
            self.wrap.replace(write).is_some_and(|last| last != write)
        } else {
            self.cut[line.write / 64] & (1 << (line.write % 64)) != 0
        };
        if split {
            self.origin = self.previous;
            self.blend = 0.;
        }
        if self.blend < 1. {
            self.blend = (self.blend + 500. / WetClock::BASE).min(1.);
            output = math::mix(self.origin, output, self.blend);
        }
        self.previous = output;
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_masks_every_older_tap_including_the_fading_head() {
        let mut tap = RoomTap::new(300);
        for i in 0..601 {
            tap.push([0.5; 2], i % 301);
        }
        tap.reset();
        let mut fresh = RoomTap::new(300);
        for i in 0..1200 {
            let signal = [i as f64, -(i as f64)];
            let delay = [300, 0, 117, 250][(i / 43) % 4];
            assert_eq!(tap.push(signal, delay), fresh.push(signal, delay));
        }
    }

    #[test]
    fn splice_marks_match_the_actual_age_of_every_slot() {
        // Independent oracle with an absolute timestamp per slot. Only
        // the test needs to store a clock as long as the delay itself.
        let mut tap = RoomTap::recall(256);
        for stride in [1, 7, 31, 115, 1024] {
            tap.reset();
            let mut ages = [None; 257];
            let mut write = 1;
            let mut prior = None;
            let mut previous = 0.;
            let mut anchor = 0.;
            let mut elapsed = 89;
            for tick in 0_u32..65536 {
                let delay = (4 + ((tick / stride) * 137) % 253) as usize;
                ages[write] = Some(tick);
                write = if write >= delay { 0 } else { write + 1 };
                let stamp = ages[write];
                let contiguous = match (prior, stamp) {
                    (None, None | Some(0)) => true,
                    (Some(a), Some(b)) => b == a + 1,
                    _ => false,
                };
                if !contiguous {
                    elapsed = 0;
                    anchor = previous;
                }
                elapsed += 1;
                let blend = (f64::from(elapsed) * 500. / 44100.).min(1.);
                let raw = stamp.map_or(0., |t| (f64::from(t) * 0.13).sin());
                let expected = anchor * (1. - blend) + raw * blend;
                let x = (f64::from(tick) * 0.13).sin();
                let output = tap.push([x, -x], delay);
                assert!(
                    (output[0] - expected).abs() < 1e-12,
                    "stride {stride}, tick {tick}, {prior:?} to {stamp:?}"
                );
                assert_eq!(output[1], -output[0]);
                prior = stamp;
                previous = expected;
            }
        }
    }
}
