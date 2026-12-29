//! BezEQ2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, bez_eq::Interpolator, delay::History, noise, ramp::Crossfade,
    resample::Parallel,
};

airwindows_dsp::plugin!(stereo, Processor, metadata::METADATA);

#[derive(Default)]
struct Processor(airwindows_dsp::ramp::Retraced<State, 5, 0b10101>);

impl Kernel<5> for Processor {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self(Kernel::prepared(c))
    }

    fn reset(&mut self) {
        self.0.reset();
    }

    fn set_block_tail(&mut self, frames: usize) {
        self.0.set_block_tail(frames);
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        // Airwindopedia describes Mid at zero cutting out the highs.
        // Couple the targets before smoothing, leaving the histories
        // unscaled and avoiding the original division by Mid.
        let mut gains = *params;
        if gains[2] == 0. {
            gains[0] = 0.;
        }
        self.0.render(precision, rate, &gains, left, right);
    }
}

// Each crossover delays by strictly less than half a period.
const MAX_PERIOD: usize = 4096;
const LATENCY: usize = 2 * (MAX_PERIOD / 2 - 1);
// The treble stays at host bandwidth. Size its delay for 192 kHz.
const INPUT: usize = (LATENCY * 192_000).div_ceil(44_100) + 1;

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
    input: airwindows_dsp::delay::PreparedHistory<[f64; 2], INPUT>,
    clock: Parallel<[f32; 5]>,
    low_mid: Band,
    low: Band,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            upper: Default::default(),
            lower: Default::default(),
            input: airwindows_dsp::delay::PreparedHistory::prepared(c),
            clock: airwindows_dsp::resample::Parallel::prepared(c),
            low_mid: Default::default(),
            low: Default::default(),
            noise: Default::default(),
        }
    }
    fn reset(&mut self) {
        self.upper = Interpolator::default();
        self.lower = Interpolator::default();
        self.input.reset();
        self.clock.reset();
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
        self.clock.start_at_zero(rate);
        let delay = (LATENCY as f64 * rate / 44_100.).ceil() as usize;
        let treble = f64::from(params[0]) * 2.;
        for (l, r) in left.iter_mut().zip(right) {
            let raw = [*l, *r];
            self.input.push(raw);
            let dry = self.input.at(delay).map(|x| x * treble);
            if let Some(([a, b], controls)) = self.clock.capture(raw, dry, *params) {
                let [high, upper, mid, lower, bass] = controls.map(f64::from);
                let upper = Timing::new(upper);
                let lower = Timing::new(lower.powf(2.0));
                let input = self.noise.input(a, b);
                let low_mid = self.upper.sample::<true>(input, upper.step, upper.trim);
                let low = self.lower.sample::<true>(low_mid, lower.step, lower.trim);

                // Apply only the two differences to the cascaded bands.
                // They cancel exactly for equal gains, even during a tap fade.
                let body = self.low_mid.align(low_mid, upper.delay, 44_100.);
                let base = self.low.align(low, upper.delay + lower.delay, 44_100.);
                let direct = if rate == 44_100. { dry } else { [0.; 2] };
                let frame = std::array::from_fn(|i| {
                    direct[i] + body[i] * (2. * (mid - high)) + base[i] * (2. * (bass - mid))
                });
                if rate == 44_100. {
                    [*l, *r] = self.noise.output(frame, precision);
                    continue;
                }
                self.clock.push(self.noise.output(frame, Precision::Double));
            }
            let ([a, b], [dl, dr]) = self.clock.frame_with_lookahead::<LATENCY>();
            [*l, *r] = [a + dl, b + dr];
        }
    }
}

#[test]
fn equal_gains_are_one_fixed_delay_during_both_crossover_sweeps() {
    for rate in [44100., 48000., 96000., 192000.] {
        let mut state = State::default();
        let latency = DESCRIPTOR.latency_at(rate) as usize;
        let signal = |i: usize| (i as f64 * 0.021).cos() * 0.25;
        for i in 0..(latency + 8192) {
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
            let dry = i.checked_sub(latency).map_or(0., signal);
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
