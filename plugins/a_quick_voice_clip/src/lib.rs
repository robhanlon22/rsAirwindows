//! AQuickVoiceClip · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, clip, math, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<Voice, 1>, metadata::METADATA);

// The two half-step clipping calls, six-tap interpolator and cancellation
// feedback share the same design frame. Guard reconstruction overshoot
// after conversion because the output must stay within the voice ceiling.
#[derive(Default)]
struct Voice(airwindows_dsp::resample::Serial<State, 1, 44100>);

impl Kernel<1> for Voice {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self(airwindows_dsp::Kernel::prepared(c))
    }
    fn reset(&mut self) {
        self.0.reset();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.0.render(precision, rate, params, left, right);
        if rate != 44100. {
            for sample in left.iter_mut().chain(right) {
                *sample = sample.clamp(-0.98, 0.98);
            }
        }
    }
}

#[derive(Default)]
struct Channel {
    history: [f64; 6],
    pending: f64,
    previous_delta: f64,
    cancellation: f64,
    high_pass: [[f64; 2]; 2],
    depth: f64,
    output: [f64; 2],
}
impl Channel {
    fn halfway(&mut self, x: f64) -> f64 {
        let [a, b, c, d, e, f] = self.history;
        self.history = [x, a, b, c, d, e];
        (x + a + b * -0.646 + c * 0.311 + d * -0.093 + e * 0.057 + f * -0.023) / 2.0
    }
    fn clip(&mut self, x: f64) -> f64 {
        let (previous, current) =
            clip::soften_pair(self.pending, x - self.cancellation, 0.5, 0.484416, || {
                self.depth += 0.1;
            });
        self.pending = current;
        previous
    }
    fn oversample(&mut self, input: f64) -> f64 {
        let halfway = self.halfway(input);
        let half = self.clip(halfway);
        let full = self.clip(input);
        let half_delta = (half - (input * 0.114 + halfway * 0.886)) / 2.0;
        let delta = (full - input) / 2.0 + half_delta - self.previous_delta * 0.431;
        self.previous_delta = delta;
        self.cancellation = self.cancellation * (1.0 - 0.0682276) + delta * 0.0682276;
        input + delta
    }
    fn filter(&mut self, input: f64, amount: f64, lane: usize) -> (f64, f64, f64) {
        let clipped = self.oversample(input);
        let peak = self.history.into_iter().map(f64::abs).fold(0.0, f64::max);
        let [voice, reference] = &mut self.high_pass[lane];
        *voice = *voice * (1.0 - amount) + clipped * amount;
        *reference = *reference * (1.0 - amount) + input * amount;
        let x = clipped - *voice;
        let [a, b] = self.output;
        self.output = [x, a];
        self.depth = (self.depth - 0.0009).clamp(0.0, 1.0);
        let smoothed = x * (1.0 - self.depth) + (x + a + b) / 3.6 * self.depth;
        (smoothed, input - *reference, (peak * 2.0).min(1.0))
    }
}
#[derive(Default)]
struct State {
    channels: [Channel; 2],
    lane: usize,
    noise: noise::Stereo,
}
impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_highpass] = params;
        let overallscale = math::scale(sample_rate);

        let amount =
            (f64::from(control_highpass).powf(3.0) * 2070.0 + 30.0) / 8000.0 / overallscale;
        for (l, r) in left.iter_mut().zip(right) {
            let [x, y] = self.noise.input(*l, *r);
            let a = self.channels[0].filter(x, amount, self.lane);
            let b = self.channels[1].filter(y, amount, self.lane);
            self.lane ^= 1;
            let [left, right] = self.noise.output([a.0, b.0], precision);
            *l = (left * (1.0 - a.2) + a.1 * a.2).clamp(-0.98, 0.98);
            *r = (right * (1.0 - b.2) + b.1 * b.2).clamp(-0.98, 0.98);
        }
    }
}
