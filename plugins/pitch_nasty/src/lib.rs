//! PitchNasty · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::{AudioGrid, History},
    math, noise, ramp,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

type Frame = [f64; 2];

const MIDDLE_C: f64 = 261.6;
// At -36 semitones the grain lasts eight middle C cycles.
const END: usize = (44_100. / MIDDLE_C * 8.) as usize;
// Three extra host frames on either side of a fractional head.
const CAPACITY: usize = (192_000.0 / MIDDLE_C * 8.0) as usize + 5;

#[derive(Default)]
struct Tape {
    line: History<Frame, CAPACITY>,
    valid: usize,
}

impl Tape {
    fn record(&mut self, frame: Frame, rate: f64) {
        self.line.push(frame);
        let stored = (rate / MIDDLE_C * 8.) as usize + 5;
        // A higher rate extends the history only with new writes.
        self.valid = (self.valid + 1).min(stored).min(CAPACITY);
    }

    fn read(&self, delay: f64, grid: &AudioGrid) -> Frame {
        let index = delay as usize;
        let sample = |i| {
            let head = grid.moving(i);
            std::array::from_fn(|ch| {
                head.read(|age| {
                    if age < self.valid {
                        self.line.at(age)[ch]
                    } else {
                        0.
                    }
                })
            })
        };
        math::mix(sample(index), sample(index + 1), delay.fract())
    }

    fn splice(
        &self,
        phase: &mut f64,
        period: f64,
        speed: f64,
        grid: &AudioGrid,
        rate: f64,
    ) -> Frame {
        // The first tap is one *design* tick into the grain. Then
        // integrate the relative speed on the host timeline.
        let width = 44100. * period;
        let advance = if self.valid == 1 {
            width
        } else {
            rate * period
        };
        *phase += (1. - speed) / advance;
        *phase -= phase.floor();
        let delay = *phase * width - 1.;
        let overlap = (44100. * 0.0015_f64).min(width * 0.4);
        let read = |age: f64| self.read(age.min(END as f64), grid);
        if delay <= 0. {
            return read(delay + width);
        }
        if delay >= overlap {
            return read(delay);
        }
        // Both taps travel at the requested pitch. Ease from the previous
        // grain as the new head clears the write position in either direction.
        let x = delay / overlap;
        math::mix(read(delay + width), read(delay), x * x * (3. - 2. * x))
    }
}

#[derive(Default)]
struct State {
    tape: Tape,
    grind: ramp::Crossfade<f64>,
    phases: [f64; 2],
    controls: ramp::Controls<4>,
    feedback: Frame,
    loop_delay: airwindows_dsp::pitch::FeedbackDelay,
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
        self.loop_delay = Default::default();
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
        let grid = AudioGrid::new(rate);
        let targets = [speed, f64::from(feedback), f64::from(trim), f64::from(wet)];
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let [speed, feedback, trim, wet] = self.controls.follow(targets, rate);
            // A later feedback edit can recirculate any retained sample.
            // Keep the dry noise guard out of the recording at all times.
            let source = [*l, *r].map(noise::flush_tiny);
            let previous = self.loop_delay.read(self.feedback, rate);
            let frame = std::array::from_fn(|ch| {
                let last = previous[ch];
                (source[ch] + last * feedback) / last.abs().max(1.0)
            });
            self.tape.record(frame, rate);
            self.feedback = self
                .grind
                .render_with(period, rate, &mut self.phases, |seconds, phase| {
                    self.tape.splice(phase, seconds, speed, &grid, rate)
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
            let grid = AudioGrid::new(rate);
            let width = 8. / MIDDLE_C;
            for i in 0..CAPACITY * 2 {
                tape.record([0.5, -0.5], rate);
                for span in [width, width / 64.] {
                    let sample = tape.splice(&mut phase, span, 4., &grid, rate);
                    assert!((0.0..1.0).contains(&phase));
                    // A short, causal interpolation window may ring at
                    // the first step. It must preserve the plateau exactly.
                    assert!((-0.15..=0.65).contains(&sample[0]));
                    if i >= CAPACITY {
                        assert!((sample[0] - 0.5).abs() < 1e-12);
                    }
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
        let grid = AudioGrid::new(44100.);
        let age = tape.valid as f64;
        assert_eq!(tape.read(age - 1., &grid), [0.5, -0.5]);
        assert_eq!(tape.read(age - 0.25, &grid), [0.125, -0.125]);
        assert_eq!(tape.read(age, &grid), [0.; 2]);
        // At the overlap midpoint only the newer grain is populated.
        let mut phase = (1. + 44100. * 0.0015 * 0.5) / 200.;
        assert_eq!(
            tape.splice(&mut phase, 200. / 44100., 1., &grid, 44100.),
            [0.5, -0.5]
        );
        tape.valid = 150;
        assert!(
            (tape.splice(&mut phase, 200. / 44100., 1., &grid, 44100.)[0] - 0.25).abs() < 1e-12
        );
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
