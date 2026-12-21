//! PitchNasty · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::History,
    math, noise, ramp,
    resample::{Linear, Ramped},
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);

// Record, splice and feed back on the same grid. Dry audio and both
// mix gains stay on the host clock, aligned to the converted return.
type Effect = Ramped<State, 6, Linear<5>>;
type Frame = [f64; 2];

const MIDDLE_C: f64 = (1. / 261.6) * 44100.;
// At -36 semitones the writer visits floor(eight cycles) + 1 slots.
const CAPACITY: usize = (MIDDLE_C * 8.) as usize + 1;

#[derive(Clone)]
struct Grain {
    writer: usize,
    reader: f64,
    wrapped: bool,
    mask: Frame,
}

impl Default for Grain {
    fn default() -> Self {
        Self {
            writer: 1,
            reader: 1.,
            wrapped: false,
            mask: [0.; 2],
        }
    }
}

impl Grain {
    fn splice(&mut self, tape: &History<Frame, CAPACITY>, width: f64, speed: f64) -> Frame {
        let length = width as usize + 1;
        // A new Grind setting forks the old heads. Fold them into
        // the new window before the first read, even on a large jump.
        if self.writer >= length {
            self.writer %= length;
        }
        if self.reader > width {
            self.reader %= width;
        }
        let written = self.writer;
        self.writer += 1;
        self.reader += speed;
        if self.wrapped && self.reader > self.writer as f64 {
            self.mask = [1.; 2];
            self.wrapped = false;
        }
        // The integer writer laps on a different tick from the
        // fractional reader. Their drift creates PitchNasty's glitches.
        if self.writer == length {
            self.writer = 0;
        }
        if self.reader > width {
            self.reader -= width;
            self.wrapped = true;
        }

        // Express the two circular reads as ages in a single continuous
        // recording. Even a reopened grain only reads the latest lap.
        let index = self.reader as usize;
        let age = if index <= written {
            written - index
        } else {
            written + length - index
        };
        let next = age.checked_sub(1).unwrap_or(length - 1);
        let pitched = math::mix(tape.at(age), tape.at(next), self.reader.fract());
        let direct = tape.at(length - 1);
        std::array::from_fn(|ch| {
            let difference = (pitched[ch] - direct[ch]).abs();
            let mask = &mut self.mask[ch];
            if *mask > 2. * difference {
                *mask = noise::flush_tiny(*mask * 0.5 + difference);
            }
            direct[ch] * *mask + pitched[ch] * (1. - *mask)
        })
    }
}

#[derive(Default)]
struct Speed {
    ramp: ramp::Level,
    settled: Option<f64>,
    excursion: Option<(f64, f64)>,
}

impl Speed {
    fn follow(&mut self, target: f64, rate: f64) -> f64 {
        // Even a fraction of a tick of accumulated travel can move
        // a later wrap to a different frame. On an isolated reversal
        // return the first step's travel while keeping both edits audible.
        if let Some((held, extra)) = self.excursion.take()
            && held == target
        {
            self.ramp = Default::default();
            return self.ramp.follow(target, rate) - extra;
        }
        let speed = self.ramp.follow(target, rate);
        if let Some(held) = self.settled.take()
            && held != target
        {
            self.excursion = Some((held, speed - held));
        }
        self.settled = (target == speed).then_some(target);
        speed
    }
}

#[derive(Default)]
struct State {
    tape: History<Frame, CAPACITY>,
    grind: ramp::Crossfade<f64>,
    grains: [Grain; 2],
    speed: Speed,
    controls: ramp::Controls<2>,
    feedback: Frame,
}

impl Kernel<6> for State {
    const GROUP_TICKS: bool = true;

    fn reset(&mut self) {
        self.tape.reset();
        self.grind = Default::default();
        self.grains = Default::default();
        self.speed = Default::default();
        self.controls = Default::default();
        self.feedback = [0.; 2];
    }

    fn render(
        &mut self,
        _: Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[note, bend, grind, feedback, trim, _] = params;
        // The stepped controls quantize at host precision.
        let note = f64::from((note * 24.0) as i32 - 12);
        let bend = f64::from(bend) * 24.0 - 12.0;
        let speed = 2.0f64.powf(note / 12.0) * 2.0f64.powf(bend / 12.0);
        let semitones = f64::from((grind * 72.0) as i32 - 36);
        let width = MIDDLE_C / 2.0f64.powf(semitones / 12.0);
        let targets = [f64::from(feedback), f64::from(trim)];
        for (l, r) in left.iter_mut().zip(right) {
            let speed = self.speed.follow(speed, rate);
            let [feedback, trim] = self.controls.follow(targets, rate);
            // A later feedback edit can recirculate any retained sample.
            // Keep denormal noise out of the recording at all times.
            let source = [*l, *r].map(noise::flush_tiny);
            self.tape.push(std::array::from_fn(|ch| {
                let last = self.feedback[ch];
                (source[ch] + last * feedback) / last.abs().max(1.0)
            }));
            self.feedback = self
                .grind
                .render_with(width, rate, &mut self.grains, |span, grain| {
                    grain.splice(&self.tape, span, speed)
                })
                .map(noise::flush_tiny);
            [*l, *r] = self.feedback.map(|x| x * trim);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_reversed_edit_restores_reader_phase_without_losing_the_first_tick() {
        for (held, target) in [(0.25, 4.), (4., 0.25), (1., 2.), (1., 0.5)] {
            let mut speed = Speed::default();
            assert_eq!(speed.follow(held, 44100.), held);
            let step = speed.follow(target, 44100.);
            assert_ne!(step, held);
            assert_eq!(step + speed.follow(held, 44100.), 2. * held);
            assert_eq!(speed.follow(held, 44100.), held);
        }
    }

    #[test]
    fn two_tick_edits_and_sweeps_keep_every_ramp_step() {
        let mut speed = Speed::default();
        let mut reference = ramp::Level::default();
        let targets = [1., 1., 4., 4., 1., 1.]
            .into_iter()
            .chain((0..257).map(|i| 0.25 + 3.75 * f64::from(i) / 256.))
            .chain(std::iter::repeat_n(0.5, 128));
        for target in targets {
            assert_eq!(
                speed.follow(target, 44100.),
                reference.follow(target, 44100.)
            );
        }
        assert_eq!(speed.follow(0.5, 44100.), 0.5);
    }

    #[test]
    fn every_grind_setting_wraps_inside_the_recording() {
        let mut tape = History::default();
        for _ in 0..CAPACITY {
            tape.push([0.5, -0.5]);
        }
        let mut grain = Grain::default();
        for semitones in -36..=36 {
            let width = MIDDLE_C / 2.0f64.powf(f64::from(semitones) / 12.);
            for speed in [0.25, 1., 4.] {
                for _ in 0..CAPACITY * 2 {
                    let sample = grain.splice(&tape, width, speed);
                    assert!(grain.writer as f64 <= width);
                    assert!((0.0..=width).contains(&grain.reader));
                    assert_eq!(sample, [0.5, -0.5]);
                }
            }
        }
    }

    #[test]
    fn lengthening_the_grain_does_not_replay_stale_samples() {
        let mut pitch = Effect::default();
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
        let mut effect = Effect::default();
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
            let mut effect = Effect::default();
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
