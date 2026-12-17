//! PitchNasty · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

type Frame = [f64; 2];

const MIDDLE_C: f64 = 261.6;
// At -36 semitones the grain lasts eight middle C cycles. Both
// heads wrap *after* the last whole sample, even at integer widths.
const CAPACITY: usize = (192_000.0 / MIDDLE_C * 8.0) as usize + 1;

#[derive(Clone, Copy, Default)]
struct Slot {
    frame: Frame,
    written: u64,
}

impl Slot {
    fn read(&self, now: u64, lifetime: u64) -> Frame {
        if now.wrapping_sub(self.written) < lifetime {
            self.frame
        } else {
            [0.0; 2]
        }
    }
}

struct Grain {
    width: f64,
    speed: f64,
    lifetime: u64,
}

impl Grain {
    fn new(rate: f64, note: f32, bend: f32, grind: f32) -> Self {
        // The two stepped controls quantize at host precision.
        let note = f64::from((note * 24.0) as i32 - 12);
        let bend = f64::from(bend) * 24.0 - 12.0;
        let speed = 2.0f64.powf(note / 12.0) * 2.0f64.powf(bend / 12.0);
        let semitones = f64::from((grind * 72.0) as i32 - 36);
        let period = 1.0 / MIDDLE_C * rate;
        let width = period / 2.0f64.powf(semitones / 12.0);
        let lifetime = (period * 8.0) as u64 + 1;
        Self {
            width,
            speed,
            lifetime,
        }
    }
}

struct Heads {
    write: usize,
    read: f64,
    wrapped: bool,
    clock: u64,
    valid: u64,
    fade: Frame,
}

impl Default for Heads {
    fn default() -> Self {
        Self {
            write: 1,
            read: 1.0,
            wrapped: false,
            clock: 0,
            valid: 0,
            fade: [0.0; 2],
        }
    }
}

impl Heads {
    fn advance(&mut self, grain: &Grain) {
        // At a higher rate the grain can hold more frames. Grow its
        // valid history only as new frames arrive.
        self.valid = (self.valid + 1).min(grain.lifetime);
        self.write += 1;
        self.read += grain.speed;
        if self.wrapped && self.read > self.write as f64 {
            self.fade = [1.0; 2];
            self.wrapped = false;
        }
        // Subtract once even after a large width reduction. The heads
        // traverse pending history before settling into the shorter grain.
        if self.write as f64 > grain.width {
            self.write = (self.write as f64 - grain.width) as usize;
        }
        if self.read > grain.width {
            self.read -= grain.width;
            self.wrapped = true;
        }
    }

    fn splice(&mut self, line: &[Slot], grain: &Grain) -> Frame {
        let end = grain.width as usize;
        let slot = |i: usize| if i > end { i - (end + 1) } else { i };
        let count = self.read as usize;
        let fraction = self.read - count as f64;
        // A short grain can leave scattered slots untouched. Keep
        // recent splices, but never replay anything older than the
        // longest grain could have held at this rate.
        let read = |index: usize| line[index].read(self.clock, self.valid);
        let a = read(slot(count));
        let b = read(slot(count + 1));
        let direct = read(self.write);
        std::array::from_fn(|ch| {
            let pitched = a[ch] * (1.0 - fraction) + b[ch] * fraction;
            let difference = (pitched - direct[ch]).abs();
            let fade = &mut self.fade[ch];
            if *fade > difference * 2.0 {
                *fade = noise::flush_tiny(*fade * 0.5 + difference);
            }
            direct[ch] * *fade + pitched * (1.0 - *fade)
        })
    }
}

struct State {
    line: Box<[Slot]>,
    heads: Heads,
    feedback: Frame,
    noise: noise::Stereo,
}
impl Default for State {
    fn default() -> Self {
        Self {
            line: vec![Slot::default(); CAPACITY].into_boxed_slice(),
            heads: Heads::default(),
            feedback: [0.0; 2],
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.line.fill(Slot::default());
        self.heads = Default::default();
        self.feedback = [0.0; 2];
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[note, bend, grind, feedback, trim, wet] = params;
        let grain = Grain::new(rate, note, bend, grind);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            // The dry guard is positive. Adding it to every return at
            // unity feedback can build a signal out of digital silence.
            let source = if feedback == 0.0 {
                dry
            } else {
                [*l, *r].map(noise::flush_tiny)
            };
            self.heads.clock = self.heads.clock.wrapping_add(1);
            let frame = std::array::from_fn(|ch| {
                let last = self.feedback[ch];
                (source[ch] + last * f64::from(feedback)) / last.abs().max(1.0)
            });
            self.line[self.heads.write] = Slot {
                frame,
                written: self.heads.clock,
            };
            self.heads.advance(&grain);
            self.feedback = self.heads.splice(&self.line, &grain).map(noise::flush_tiny);
            let pitched = self.feedback.map(|x| x * f64::from(trim));
            [*l, *r] = self
                .noise
                .output(math::mix(dry, pitched, f64::from(wet)), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_longest_grain_fits_at_every_supported_rate() {
        let longest = Grain::new(192_000., 1., 1., 0.);
        assert_eq!(longest.lifetime, CAPACITY as u64);
        // Both heads traverse pending samples after a large reduction.
        let shortest = Grain::new(44_100., 1., 1., 1.);
        let line = vec![Slot::default(); CAPACITY];
        let mut heads = Heads::default();
        for grain in [&longest, &shortest, &longest] {
            for _ in 0..CAPACITY * 2 {
                assert!(heads.write < CAPACITY);
                heads.advance(grain);
                assert!(heads.read <= longest.width);
                heads.splice(&line, grain);
            }
        }
    }

    #[test]
    fn the_two_interpolation_taps_and_direct_path_expire_independently() {
        let grain = Grain::new(44_100., 0.5, 0.5, 0.);
        let mut heads = Heads {
            clock: 4,
            valid: grain.lifetime,
            write: 8,
            read: 3.25,
            ..Heads::default()
        };
        let mut line = vec![Slot::default(); CAPACITY];
        let recent = heads.clock.wrapping_sub(grain.lifetime - 1);
        let expired = recent.wrapping_sub(1);
        for (index, weight) in [(3, 0.75), (4, 0.25), (8, 1.0)] {
            for i in [3, 4, 8] {
                line[i] = Slot {
                    frame: [0.5, -0.5],
                    written: if i == index { recent } else { expired },
                };
            }
            heads.fade = if index == 8 { [1.; 2] } else { [0.; 2] };
            assert_eq!(heads.splice(&line, &grain), [0.5 * weight, -0.5 * weight]);
        }
    }

    #[test]
    fn lengthening_the_grain_does_not_replay_stale_samples() {
        let mut pitch = State::default();
        let mut render = |grind, input: f64, frames| {
            let mut l = [input; 1024];
            let mut r = [-input; 1024];
            pitch.render(
                Precision::Double,
                44_100.,
                &[1., 1., grind, 0., 1., 1.],
                &mut l[..frames],
                &mut r[..frames],
            );
            l.into_iter().chain(r).map(f64::abs).fold(0., f64::max)
        };
        render(0., 0.25, 512);
        for _ in 0..64 {
            render(1., 0., 1024);
        }
        render(1., 0., 2);
        assert!(render(0., 0., 1024) < 1e-6);
    }

    #[test]
    fn a_faster_rate_cannot_make_an_expired_grain_valid_again() {
        let mut effect = State::default();
        let mut render = |rate, grind, input: f64, n| {
            let mut left = [input; 2048];
            let mut right = [-input; 2048];
            effect.render(
                Precision::Double,
                rate,
                &[1., 1., grind, 0., 1., 1.],
                &mut left[..n],
                &mut right[..n],
            );
            left[..n]
                .iter()
                .chain(&right[..n])
                .map(|x| x.abs())
                .fold(0., f64::max)
        };
        render(44_100., 0., 0.25, 512);
        render(44_100., 1., 0., 2048);
        for _ in 0..3 {
            let peak = render(192_000., 0., 0., 1024);
            assert!(peak < 1e-6, "reopened at {peak}");
        }
    }

    #[test]
    fn feedback_sustains_input_without_self_excitation_on_silence() {
        for feedback in [0.999, 1.] {
            let mut effect = State::default();
            let mut run = |input: f64| {
                let mut l = [input; 1024];
                let mut r = [-input; 1024];
                effect.render(
                    Precision::Double,
                    44_100.,
                    &[0., 0., 1., feedback, 1., 1.],
                    &mut l,
                    &mut r,
                );
                assert!(l.iter().zip(r).all(|(&x, y)| x == -y));
                l.into_iter().map(f64::abs).fold(0., f64::max)
            };
            for _ in 0..64 {
                assert_eq!(run(0.), 0.);
            }
            assert!(run(0.125) > 0.1);
            assert!(run(0.) > 0.1);
            assert!(run(0.) > 0.01);
        }
    }
}
