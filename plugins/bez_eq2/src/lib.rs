//! BezEQ2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, bez_eq::Interpolator, delay::History, math, noise, ramp::Crossfade,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

// Each crossover delays by strictly less than half a period.
const MAX_PERIOD: usize = 4096;
const LATENCY: usize = 2 * (MAX_PERIOD / 2 - 1);

#[derive(Default)]
struct Band {
    history: History<[f64; 2], MAX_PERIOD>,
    tap: Crossfade<usize>,
}

impl Band {
    fn reset(&mut self) {
        self.history.reset();
        self.tap = Crossfade::default();
    }

    fn align(&mut self, frame: [f64; 2], delay: usize, rate: f64) -> [f64; 2] {
        self.history.push(frame);
        let (a, b, mix) = self.tap.advance(LATENCY - delay, rate);
        let first = self.history.at(a);
        if a == b {
            return first;
        }
        let second = self.history.at(b);
        std::array::from_fn(|i| first[i] + (second[i] - first[i]) * mix)
    }
}

struct Timing {
    step: f64,
    trim: f64,
    delay: usize,
}
impl Timing {
    fn new(frequency: f64) -> Self {
        let period = (1.0 / frequency.clamp(1e-5, 1.0))
            .floor()
            .min(MAX_PERIOD as f64);
        let step = 1.0 / period;
        let trim = 1.0 - step * (period / (period + 1.0));
        Self {
            step,
            trim,
            delay: (period * 0.5 * trim) as usize,
        }
    }
}

#[derive(Default)]
struct State {
    upper: Interpolator,
    lower: Interpolator,
    input: History<[f64; 2], MAX_PERIOD>,
    low_mid: Band,
    low: Band,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.upper = Interpolator::default();
        self.lower = Interpolator::default();
        self.input.reset();
        self.low_mid.reset();
        self.low.reset();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [treble, upper, mid, lower, bass] = params.map(f64::from);
        let [treble, mid, bass] = [treble, mid, bass].map(|gain| gain * 2.0);
        let scale = math::scale(rate);
        let upper = Timing::new(upper / scale);
        let lower = Timing::new(lower.powf(2.0) / scale);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let low_mid = self.upper.sample::<true>(input, upper.step, upper.trim);
            let low = self.lower.sample::<true>(low_mid, lower.step, lower.trim);

            // Give every band the same reference time. Use the gain
            // differences on the two low passes so equal gains cancel
            // exactly, even halfway through a change in either read head.
            self.input.push([*l, *r]);
            let dry = self.input.at(LATENCY);
            let body = self.low_mid.align(low_mid, upper.delay, rate);
            let base = self.low.align(low, upper.delay + lower.delay, rate);
            let frame = std::array::from_fn(|i| {
                dry[i] * treble + body[i] * (mid - treble) + base[i] * (bass - mid)
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[test]
fn equal_gains_are_one_fixed_delay_during_both_crossover_sweeps() {
    for rate in [44100., 48000., 96000., 192000.] {
        let mut state = State::default();
        assert_eq!(DESCRIPTOR.latency_at(rate) as usize, LATENCY);
        let signal = |i: usize| (i as f64 * 0.021).cos() * 0.25;
        for i in 0..(LATENCY + 8192) {
            let a = i % 2048;
            let x = a.min(2048 - a) as f32 / 1024.;
            let mut left = [signal(i)];
            let mut right = [-left[0]];
            state.render(
                Precision::Double,
                rate,
                &[0.375, x, 0.375, 1. - x, 0.375],
                &mut left,
                &mut right,
            );
            let dry = i.checked_sub(LATENCY).map_or(0., signal);
            assert_eq!([left[0], right[0]], [dry * 0.75, -dry * 0.75]);
        }
    }
}

#[test]
fn unequal_bands_crossfade_at_extreme_moves() {
    let mut band = Band::default();
    for i in 0..MAX_PERIOD {
        band.align([if i % 2 == 0 { 0.25 } else { -0.25 }; 2], 0, 48000.);
    }
    let first = band.align([0.25; 2], LATENCY - 1, 48000.);
    assert!((first[0] - 0.25).abs() < 0.006);
    for i in 1..=100 {
        let next = band.align(
            [if i % 2 == 0 { 0.25 } else { -0.25 }; 2],
            LATENCY - 1,
            48000.,
        );
        if i == 100 {
            assert_eq!(next, [-0.25; 2]);
        }
    }
}
