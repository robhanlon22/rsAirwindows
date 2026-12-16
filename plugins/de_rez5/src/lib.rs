//! DeRez5 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    de_rez::{Interpolator, Stereo, Tone},
    math, noise,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    filters: Stereo,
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
    fn reduce(&mut self, points: &mut Interpolator, dry: f64, input: f64, timing: &Timing) -> f64 {
        let rising = dry > self.last;
        if rising == self.rising {
            self.duration += timing.increment;
        } else {
            self.duration = timing.after_turn;
        }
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
        if self
            .filters
            .prepare(&tone, timing.increment > 0., left.len())
        {
            // Take the first new sample immediately. The direction and
            // duration trackers still follow the dry input during bypass.
            for clock in &mut self.clocks {
                clock.step = 1.;
            }
        }
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = self
                .filters
                .process(dry, &tone, |ch, points, sample| {
                    self.clocks[ch].reduce(points, dry[ch], sample, &timing)
                })
                .map(|x| x * output);
            [*l, *r] = self.noise.output_decorrelated(processed, precision);
        }
    }
}
