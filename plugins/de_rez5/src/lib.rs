//! DeRez5 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    de_rez::{Interpolator, Signal, Stereo, Tone},
    noise,
    stages::StereoSilence,
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::resample::Ramped<State, 6, State>;

#[derive(Default)]
struct State {
    filters: Stereo<[(Interpolator, AdaptiveClock); 2]>,
    silence: StereoSilence,
    running: Timing,
    timing: Option<airwindows_dsp::ramp::Levels<2>>,
    controls: airwindows_dsp::ramp::Controls<2>,
    direct: airwindows_dsp::ramp::Control,
    noise: noise::Stereo,
}

/// Shared capture settings. Each channel measures its own direction
/// and duration between turns.
#[derive(Default, Clone, Copy)]
struct Timing {
    increment: f64,
    after_turn: f64,
    max_period: f64,
    width: f64,
}

impl Timing {
    fn new(rate: f64, trim: f64, width: f64) -> Self {
        let max_period = if rate < 0.999999 {
            (1.0 / (1.0 - rate)).trunc()
        } else {
            999999.0
        };
        Self {
            increment: rate + trim,
            after_turn: trim + 1.0,
            max_period,
            width,
        }
    }
}

#[derive(Clone, Copy)]
struct AdaptiveClock {
    step: f64,
    last_interval: (f64, f64),
    last: f64,
    held: Signal,
    duration: f64,
    rising: bool,
}

impl Default for AdaptiveClock {
    fn default() -> Self {
        Self {
            step: 1.0,
            last_interval: (0., 0.),
            last: 0.0,
            held: Signal::default(),
            duration: 1.0,
            rising: false,
        }
    }
}

impl AdaptiveClock {
    // A fresh one-tick capture cannot use fractional progress from
    // the expired interval. The turn detector still follows the input.
    fn restart(&mut self, points: &mut Interpolator) {
        *points = Interpolator::default();
        self.step = 1.;
        self.last_interval = (0., 0.);
        self.held = Signal::default();
    }

    #[inline]
    fn reduce(
        &mut self,
        points: &mut Interpolator,
        dry: f64,
        input: Signal,
        timing: &Timing,
    ) -> Signal {
        // Detect turns on the same design samples as the capture.
        let rising = dry > self.last;
        self.duration = if rising == self.rising {
            self.duration + timing.increment
        } else {
            timing.after_turn
        };
        self.rising = rising;
        self.last = dry;
        if timing.increment <= 0.0 {
            return self.held;
        }
        if points.advance(input, self.step) {
            let old = self.step;
            self.step = 1. / timing.max_period.min(self.duration.trunc()).max(1.0);
            points.retime(old, self.step);
            let interval = (timing.increment, timing.after_turn);
            if self.last_interval != interval {
                points.shorten(self.held, old, self.step);
                self.last_interval = interval;
            }
        }
        self.held = points.transition(points.interpolate(timing.width, self.step));
        self.held
    }
}

fn capture_level(interval: f32, trim: f32) -> f64 {
    airwindows_dsp::ramp::engagement(1. - f64::from(interval.min(trim)))
}

// At the neutral preset all sections are bypassed. Subtract only the
// unprocessed contribution on the design grid, returning it at native
// bandwidth in a latency-aligned path with the same two-ms gain law.
impl airwindows_dsp::resample::Balance<6> for State {
    fn gains(&[interval, trim, _, bright, bass, output]: &[f32; 6]) -> [f64; 2] {
        let direct = (1. - capture_level(interval, trim)) * Tone::new(bright, bass).direct();
        [1., direct * f64::from(output)]
    }
}

impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[derez, trim, square, bright, bass, output] = params;
        let tone = Tone::new(bright, bass);
        let output = f64::from(output);
        let amount = capture_level(derez, trim);
        let rate = 1.0 - f64::from(derez).powf(3.);
        let trim = (1.0 - f64::from(trim)) * 16.0;
        let targets = [output, 1.0 - f64::from(square).powf(3.)];
        let direct = <Self as airwindows_dsp::resample::Balance<6>>::gains(params)[1];
        if amount == 0. {
            // The bypass already fades out the running clock. A fresh
            // capture must start at the requested interval, even after
            // a shorter pause than the lifetime of the previous sample.
            self.timing = None;
        }
        self.filters
            .prepare(&tone, amount, left.len(), |channels, change| {
                for (ch, (points, clock)) in channels.iter_mut().enumerate() {
                    if points.resume(change, ch) {
                        clock.restart(points);
                    }
                }
            });
        self.silence.visit(left, right, |l, r, quiet| {
            let [output, width] = self.controls.follow(targets, sample_rate);
            if self.filters.retune() {
                let [rate, trim] = self
                    .timing
                    .get_or_insert_default()
                    .follow([rate, trim], sample_rate);
                self.running = Timing::new(rate, trim, width);
            } else {
                self.running.width = width;
            }
            let raw = [*l, *r];
            let dry = self.noise.input(*l, *r);
            let dry_gain = self.direct.at_rate(direct, sample_rate);
            let processed =
                self.filters
                    .process(raw, quiet, dry, &tone, |channels, samples, mix| {
                        let current = if mix > 0. {
                            &self.running
                        } else {
                            &Timing::new(0., 0., width)
                        };
                        std::array::from_fn(|ch| {
                            let (points, clock) = &mut channels[ch];
                            let sample = samples[ch];
                            if mix == 0. {
                                points.bypass(sample);
                            }
                            sample.mix(clock.reduce(points, raw[ch], sample, current), mix)
                        })
                    });
            let delta = std::array::from_fn(|ch| processed[ch] * output - dry[ch] * dry_gain);
            [*l, *r] = self.noise.output_decorrelated(delta, precision);
        });
    }
}

#[test]
fn bass_cut_uses_whole_design_ticks_for_both_passes() {
    // At 0.93 the original Bassis period is floor(4 / 0.93^4) = 5.
    // Each pass applies gain 6/5 until the first captured point enters.
    let mut state = State::default();
    let mut left = [0.25; 6];
    let mut right = [-0.25; 6];
    state.render(
        Precision::Double,
        44100.,
        &[1., 1., 0., 1., 0.93, 1.],
        &mut left,
        &mut right,
    );
    for sample in &left[..5] {
        assert!((*sample - 0.36).abs() < 1e-14);
    }
    assert!(left[5] < left[4]);
    assert_eq!(right, left.map(|x| -x));
}

#[test]
fn repeated_short_gaps_release_bassis_and_the_sample_clock() {
    let flat = [1., 1., 0., 1., 0., 1.];
    for on in [[1., 1., 0., 1., 0.5, 1.], [0.25, 0., 0., 1., 0., 1.]] {
        airwindows_validation::checks::assert_sparse_release::<Effect, _>(on, flat);
    }
}

#[test]
fn a_fresh_interval_keeps_the_direction_detector() {
    let mut points = Interpolator::default();
    assert!(!points.advance(Signal::default(), 0.25));
    let mut clock = AdaptiveClock {
        step: 0.25,
        duration: 7.,
        last: 0.5,
        rising: true,
        ..Default::default()
    };
    clock.restart(&mut points);
    assert_eq!(clock.step, 1.);
    assert!(!points.advance(Signal::default(), 0.75));
    assert_eq!((clock.duration, clock.last, clock.rising), (7., 0.5, true));
}
