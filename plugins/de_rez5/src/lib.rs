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
    filters: Stereo,
    silence: StereoSilence,
    clocks: [AdaptiveClock; 2],
    capture: airwindows_dsp::ramp::Switch,
    controls: airwindows_dsp::ramp::Controls<2>,
    retiring: f64,
    direct: airwindows_dsp::ramp::Control,
    noise: noise::Stereo,
}

/// Parameters held for a block. The input direction and the time
/// between turns still belong to the individual channel.
struct Timing {
    increment: f64,
    after_turn: f64,
    max_period: f64,
    width: f64,
}

impl Timing {
    fn new(derez: f32, trim: f32, square: f32) -> Self {
        let rate = 1.0 - f64::from(derez).powf(3.);
        let trim = (1.0 - f64::from(trim)) * 16.0;
        let max_period = if rate < 0.999999 {
            (1.0 / (1.0 - rate)).trunc()
        } else {
            999999.0
        };
        Self {
            increment: rate + trim,
            after_turn: trim + 1.0,
            max_period,
            width: 1.0 - f64::from(square).powf(3.0),
        }
    }
}

struct AdaptiveClock {
    step: f64,
    last_interval: (f64, f64),
    last: f64,
    held: Signal,
    tail: Signal,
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
            tail: Signal::default(),
            duration: 1.0,
            rising: false,
        }
    }
}

impl AdaptiveClock {
    #[inline]
    fn reduce(
        &mut self,
        points: &mut Interpolator,
        dry: f64,
        input: Signal,
        timing: &Timing,
        continuing: f64,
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
            self.tail = self.held;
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
        let live = points.transition(points.interpolate(timing.width, self.step));
        self.held = self.tail.mix(live, continuing);
        self.held
    }
}

// At the neutral preset all sections are bypassed. Subtract only the
// unprocessed contribution on the design grid, returning it at native
// bandwidth in a latency-aligned path with the same two-ms gain law.
impl airwindows_dsp::resample::Balance<6> for State {
    fn gains(&[interval, trim, _, bright, bass, output]: &[f32; 6]) -> [f64; 2] {
        let direct = interval == 1. && trim == 1. && Tone::new(bright, bass).bypassed();
        [1., if direct { f64::from(output) } else { 0. }]
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        // Clear the filters in place. Only the clocks and noise seeds
        // require nonzero initial values.
        self.filters = Stereo::default();
        self.silence = StereoSilence::default();
        self.clocks = Default::default();
        self.controls = Default::default();
        self.capture = Default::default();
        self.retiring = 0.;
        self.direct = Default::default();
        self.noise = Default::default();
    }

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
        let mut timing = Timing::new(derez, trim, square);
        let targets = [output, timing.width];
        let direct = <Self as airwindows_dsp::resample::Balance<6>>::gains(params)[1];
        let restart = self
            .filters
            .prepare(&tone, timing.increment > 0., left.len());
        for (ch, (clock, expired)) in self.clocks.iter_mut().zip(restart).enumerate() {
            if expired {
                self.filters.restart_interval(ch);
                clock.step = 1.;
                clock.tail = Signal::default();
                clock.held = Signal::default();
            }
        }
        self.silence.visit(left, right, |l, r, quiet| {
            let [output, width] = self.controls.follow(targets, sample_rate);
            timing.width = width;
            // The old capture keeps fading out even if a quick edit
            // reopens the clock before it reaches complete bypass.
            let active = timing.increment > 0.;
            let mix = self.capture.advance(active, sample_rate);
            self.retiring = if active {
                (self.retiring - 500. / sample_rate).max(0.)
            } else {
                mix
            };
            let continuing = if self.retiring > 0. {
                1. - self.retiring / mix
            } else {
                1.
            };
            let raw = [*l, *r];
            let dry = self.noise.input(*l, *r);
            let dry_gain = self.direct.at_rate(direct, sample_rate);
            let processed = self
                .filters
                .process(raw, quiet, dry, &tone, |ch, points, sample| {
                    sample.mix(
                        self.clocks[ch].reduce(points, raw[ch], sample, &timing, continuing),
                        mix,
                    )
                });
            let delta = std::array::from_fn(|ch| processed[ch] * output - dry[ch] * dry_gain);
            [*l, *r] = self.noise.output_decorrelated(delta, precision);
        });
    }
}

#[test]
fn repeated_short_gaps_release_bassis_and_the_sample_clock() {
    let flat = [1., 1., 0., 1., 0., 1.];
    for on in [[1., 1., 0., 1., 0.5, 1.], [0.25, 0., 0., 1., 0., 1.]] {
        airwindows_validation::checks::assert_sparse_release::<Effect, _>(on, flat);
    }
}
