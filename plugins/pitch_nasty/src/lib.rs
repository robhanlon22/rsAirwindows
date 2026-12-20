//! PitchNasty · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, delay::History, math, noise, ramp};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

type Frame = [f64; 2];

const MIDDLE_C: f64 = 261.6;
// At -36 semitones the grain lasts eight middle C cycles.
const CAPACITY: usize = (192_000.0 / MIDDLE_C * 8.0) as usize + 1;

#[derive(Default)]
struct Tape {
    line: History<Frame, CAPACITY>,
    valid: usize,
    oldest: usize,
}

impl Tape {
    fn record(&mut self, frame: Frame, rate: f64) {
        self.line.push(frame);
        self.oldest = (rate / MIDDLE_C * 8.) as usize;
        // A higher rate extends the history only with new writes.
        self.valid = (self.valid + 1).min(self.oldest + 1);
    }

    fn read(&self, delay: f64) -> Frame {
        let delay = delay.min(self.oldest as f64);
        let index = delay as usize;
        let sample = |age| {
            if age < self.valid {
                self.line.at(age)
            } else {
                [0.; 2]
            }
        };
        math::mix(sample(index), sample(index + 1), delay.fract())
    }

    fn splice(&self, phase: &mut f64, width: f64, speed: f64, rate: f64) -> Frame {
        // Advance the distance between the heads, in grain cycles.
        // Truncating only the write head on every wrap detunes unison.
        *phase += (1. - speed) / width;
        *phase -= phase.floor();
        // The original reads after advancing both heads. At unison the
        // next write position holds the frame from one grain ago.
        let delay = *phase * width - 1.;
        let overlap = (rate * 0.0015).min(width * 0.4);
        if delay <= 0. {
            return self.read(delay + width);
        }
        if delay >= overlap {
            return self.read(delay);
        }
        // Both taps travel at the requested pitch. Ease from the previous
        // grain as the new head clears the write position in either direction.
        let x = delay / overlap;
        math::mix(
            self.read(delay + width),
            self.read(delay),
            x * x * (3. - 2. * x),
        )
    }
}

#[derive(Default)]
struct State {
    tape: Tape,
    grind: ramp::Crossfade<f64>,
    phases: [f64; 2],
    controls: ramp::Controls<4>,
    feedback: Frame,
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.tape.line.reset();
        self.tape.valid = 0;
        self.grind = Default::default();
        self.phases = [0.; 2];
        self.controls = Default::default();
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
        // The stepped controls quantize at host precision.
        let note = f64::from((note * 24.0) as i32 - 12);
        let bend = f64::from(bend) * 24.0 - 12.0;
        let speed = 2.0f64.powf(note / 12.0) * 2.0f64.powf(bend / 12.0);
        let semitones = f64::from((grind * 72.0) as i32 - 36);
        let period = (1. / MIDDLE_C) / 2.0f64.powf(semitones / 12.0);
        let targets = [speed, f64::from(feedback), f64::from(trim), f64::from(wet)];
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let [speed, feedback, trim, wet] = self.controls.follow(targets, rate);
            // A later feedback edit can recirculate any retained sample.
            // Keep the dry noise guard out of the recording at all times.
            let source = [*l, *r].map(noise::flush_tiny);
            let frame = std::array::from_fn(|ch| {
                let last = self.feedback[ch];
                (source[ch] + last * feedback) / last.abs().max(1.0)
            });
            self.tape.record(frame, rate);
            self.feedback = self
                .grind
                .render_with(period, rate, &mut self.phases, |seconds, phase| {
                    self.tape.splice(phase, seconds * rate, speed, rate)
                })
                .map(noise::flush_tiny);
            let pitched = self.feedback.map(|x| x * trim);
            [*l, *r] = self.noise.output(math::mix(dry, pitched, wet), precision);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_longest_grain_fits_at_every_supported_rate() {
        let mut tape = Tape::default();
        let mut phase = 0.;
        for rate in [192_000., 44_100., 192_000.] {
            let width = rate / MIDDLE_C * 8.;
            for _ in 0..CAPACITY * 2 {
                tape.record([0.5, -0.5], rate);
                for span in [width, width / 64.] {
                    let sample = tape.splice(&mut phase, span, 4., rate);
                    assert!((0.0..1.0).contains(&phase));
                    assert!((0.0..=0.5).contains(&sample[0]));
                    assert_eq!(sample[0], -sample[1]);
                }
            }
        }
        assert_eq!(tape.valid, CAPACITY);
    }

    #[test]
    fn both_interpolation_taps_and_the_previous_grain_expire_independently() {
        let mut tape = Tape::default();
        for _ in 0..CAPACITY {
            tape.record([0.5, -0.5], 192000.);
        }
        tape.record([0.5, -0.5], 44100.);
        tape.record([0.5, -0.5], 192000.);
        let age = tape.valid as f64;
        assert_eq!(tape.read(age - 1.), [0.5, -0.5]);
        assert_eq!(tape.read(age - 0.25), [0.125, -0.125]);
        assert_eq!(tape.read(age), [0.; 2]);
        // At the overlap midpoint only the newer grain is populated.
        let mut phase = 0.205;
        assert_eq!(tape.splice(&mut phase, 200., 1., 192000.), [0.5, -0.5]);
        tape.valid = 150;
        assert!((tape.splice(&mut phase, 200., 1., 192000.)[0] - 0.25).abs() < 1e-12);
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
