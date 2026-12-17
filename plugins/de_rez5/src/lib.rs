//! DeRez5 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    de_rez::{Interpolator, Signal, Stereo, Tone},
    math, noise,
    stages::StereoSilence,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    filters: Stereo,
    silence: StereoSilence,
    clocks: [AdaptiveClock; 2],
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
    fn new(derez: f32, trim: f32, square: f32, scale: f64) -> Self {
        let rate = 1.0 - f64::from(derez).powf(2.0 + scale);
        let trim = (1.0 - f64::from(trim)) * 16.0 * scale;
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
    last: f64,
    duration: f64,
    rising: bool,
}

impl Default for AdaptiveClock {
    fn default() -> Self {
        Self {
            step: 1.0,
            last: 0.0,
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
    ) -> Signal {
        let rising = dry > self.last;
        // Compute the continuation up front so a direction change
        // can select the next duration without a branch.
        let continued = self.duration + timing.increment;
        self.duration = if rising == self.rising {
            continued
        } else {
            timing.after_turn
        };
        self.rising = rising;
        self.last = dry;
        if timing.increment <= 0.0 {
            return input;
        }
        if points.advance(input, self.step) {
            self.step = 0.99999999 / timing.max_period.min(self.duration.trunc()).max(1.0);
        }
        points.interpolate(timing.width)
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        // Clear the filters in place. Only the clocks and noise seeds
        // require nonzero initial values.
        self.filters = Stereo::default();
        self.silence = StereoSilence::default();
        self.clocks = Default::default();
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
        let scale = math::scale(sample_rate);
        let tone = Tone::new(bright, bass, scale);
        let output = f64::from(output);
        let timing = Timing::new(derez, trim, square, scale);
        let restart = self
            .filters
            .prepare(&tone, timing.increment > 0., left.len());
        for (clock, expired) in self.clocks.iter_mut().zip(restart) {
            if expired {
                clock.step = 1.;
            }
        }
        self.silence.visit(left, right, |l, r, quiet| {
            let raw = [*l, *r];
            let dry = self.noise.input(*l, *r);
            let processed = self
                .filters
                .process(raw, quiet, dry, &tone, |ch, points, sample| {
                    self.clocks[ch].reduce(points, dry[ch], sample, &timing)
                })
                .map(|x| x * output);
            [*l, *r] = self.noise.output_decorrelated(processed, precision);
        });
    }
}

#[test]
fn repeated_short_gaps_release_bright_bassis_and_the_sample_clock() {
    let flat = [1., 1., 0., 1., 0., 1.];
    for on in [
        [1., 1., 0., 0., 0., 1.],
        [1., 1., 0., 1., 0.5, 1.],
        [0.25, 0., 0., 1., 0., 1.],
    ] {
        airwindows_validation::checks::assert_sparse_release::<State, _>(on, flat);
    }
}
