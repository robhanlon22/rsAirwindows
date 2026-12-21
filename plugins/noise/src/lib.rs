//! Noise · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, delay::Weights, math, noise};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<Color, 6, 0b111001>;

use airwindows_dsp::noise::{UINT_MAX, Walk, WalkClock, smoothing_weights};
const SHAPES: [i32; 39] = [
    3, 3, 5, 7, 11, 13, 17, 19, 23, 27, 31, 53, 71, 113, 131, 173, 191, 233, 293, 311, 373, 419,
    431, 479, 541, 593, 613, 673, 719, 733, 797, 839, 907, 971, 1013, 1031, 1087, 1091, 1151,
];

#[derive(Default)]
struct Channel {
    walk: Walk,
    prior: [f64; 2],
    rumble: [f64; 2],
    surge: f64,
}
impl Channel {
    // Only the signal captured before HighCut moved needs extra damping.
    // A low envelope can close the filter even while input continues.
    fn lower_cutoff(&mut self, target: f64) {
        if (target * self.surge).powf(5.0) >= math::NEAR_DC {
            return;
        }
        for (prior, current) in self.prior.iter_mut().zip(&mut self.walk.filters) {
            *prior += std::mem::take(current);
        }
    }

    fn cutoff(&mut self, x: f64, seed: u32, target: f64, decay: f64) -> f64 {
        let draw = f64::from(seed) / UINT_MAX;
        if self.surge < x.abs() {
            self.surge = (self.surge + draw * (x.abs() - self.surge)).min(1.0);
        } else {
            self.surge = (self.surge - draw * (self.surge - x.abs()) * decay).max(0.0);
        }
        (target * self.surge).powf(5.0).min(1.0)
    }
    fn generate(&mut self, lane: usize, seed: u32, turn: bool, cutoff: f64, rumble: f64) -> f64 {
        self.walk.reverse();
        self.walk.step(seed, turn, cutoff, lane);
        let [a, b] = self.walk.filters;
        let tail = &mut self.prior[lane];
        if tail.abs() < 1.0e-30 {
            *tail = 0.0;
        } else {
            *tail = math::one_pole(*tail, 0.0, cutoff);
        }
        let x = (a + self.prior[0]) + (b + self.prior[1]);
        self.rumble[lane] = math::one_pole(self.rumble[lane], x, rumble);
        (x - (self.rumble[0] + self.rumble[1])) * (1.0 - rumble)
    }
}
// Upstream switches from 0.1 at zero to about 0.001 at the first
// nonzero setting. Join those rates over the first 1% of travel.
// Keep the original cubic unchanged above the join, including hold.
fn decay_step(value: f32) -> f64 {
    let v = f64::from(value);
    let cubic = 0.001 - (1. - (1. - v).powf(3.)) * 0.001;
    let t = (100. * v).min(1.);
    let weight = (1. - t) * (1. - t) * (1. + 2. * t);
    cubic + (0.1 - cubic) * weight
}

#[derive(Default)]
struct State {
    clock: WalkClock,
    high_cut: f32,
    channels: [Channel; 2],
    lane: usize,
    noise: noise::Stereo,
}
impl Kernel<6> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[high, low, shape, decay, _, wet] = params;
        let target = f64::from(high) * 3.5;
        if high < self.high_cut {
            for channel in &mut self.channels {
                channel.lower_cutoff(target);
            }
        }
        self.high_cut = high;
        let shape = SHAPES[(f64::from(shape) * 38.0) as usize];
        let low = (f64::from(low) * 22.0) as i32 + 1;
        let decay = decay_step(decay);
        let wet = f64::from(wet) * 0.01;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let old = [self.noise.left, self.noise.right];
            self.noise.advance();
            let next = [self.noise.left, self.noise.right];
            let turn = self.clock.tick(&[170003, 17011, shape, low]);
            let frame = std::array::from_fn(|i| {
                let channel = &mut self.channels[i];
                let cutoff = channel.cutoff(dry[i], old[i], target, decay);
                let generated = channel.generate(self.lane, next[i], turn, cutoff, target * 0.005);
                generated * wet + dry[i] * (1.0 - wet)
            });
            self.lane ^= 1;
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

impl airwindows_dsp::resample::Direct<6> for State {
    fn direct(input: [f64; 2], p: &[f32; 6]) -> [f64; 2] {
        input.map(|x| x * (1. - 0.01 * f64::from(p[5])))
    }
}

// Distance filters the sum, including the foreground. Apply the short
// window at host bandwidth, with the control aligned to that same sum.
#[derive(Default)]
struct Color {
    source: airwindows_dsp::resample::Calibrated<State, 6>,
    distance: airwindows_dsp::delay::History<f32, 256>,
    fir: airwindows_dsp::delay::Fir<64>,
    weights: Weights<64>,
    setting: (f64, f32),
}
impl Kernel<6> for Color {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            source: airwindows_dsp::Kernel::prepared(c),
            distance: Default::default(),
            fir: Default::default(),
            weights: Default::default(),
            setting: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.source.reset();
        self.distance.reset();
        self.fir = Default::default();
        self.setting = (0., 0.);
    }
    fn accepts_curve(rate: f64) -> bool {
        <airwindows_dsp::resample::Calibrated<State, 6> as Kernel<6>>::accepts_curve(rate)
    }
    fn render_curve(
        &mut self,
        precision: Precision,
        rate: f64,
        curve: &[[f32; 6]],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.source
            .render_curve(precision, rate, curve, left, right);
        self.filter(
            rate,
            curve.iter().map(|p| p[4]),
            left,
            right,
            Weights::audio_curve(rate, 44100., curve.len()),
        );
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.source.render(precision, rate, params, left, right);
        self.filter(rate, std::iter::repeat(params[4]), left, right, |weights| {
            Weights::audio(rate, 44100., weights)
        });
    }
}
impl Color {
    fn filter(
        &mut self,
        rate: f64,
        settings: impl Iterator<Item = f32>,
        left: &mut [f64],
        right: &mut [f64],
        mut project: impl FnMut([f64; 10]) -> Weights<64>,
    ) {
        let lag = airwindows_dsp::resample::parallel_latency(rate) as usize;
        for ((l, r), distance) in left.iter_mut().zip(right).zip(settings) {
            self.distance.push(distance);
            let distance = self.distance.at(lag);
            if self.setting != (rate, distance) {
                self.weights = project(smoothing_weights(f64::from(distance)));
                self.setting = (rate, distance);
            }
            [*l, *r] = self.fir.process([*l, *r], &self.weights);
        }
    }
}

#[test]
fn decay_reaches_the_fast_release_without_an_endpoint_jump() {
    assert_eq!(decay_step(0.), 0.1);
    assert!((decay_step(f32::EPSILON) - 0.1).abs() < 1e-9);
    let mut previous = 0.1;
    for i in 1..=2000 {
        let step = decay_step(i as f32 / 100000.);
        assert!((0.0..0.00015).contains(&(previous - step)));
        previous = step;
    }
    assert_eq!(decay_step(0.5), 0.000125);
    assert_eq!(decay_step(1.), 0.);
}
