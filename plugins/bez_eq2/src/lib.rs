//! BezEQ2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, bez_eq::Interpolator, delay::History, noise, ramp::Crossfade,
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

// The original crossover predelays are audible, setting-dependent delay
// taps. Keeping them at their actual lengths avoids a permanent 93 ms
// delay just to accommodate the least-used end of both controls.
const MAX_PERIOD: usize = 4096;

#[derive(Default)]
struct Delay<const CHANNELS: usize>
where
    [f64; CHANNELS]: Default,
{
    history: History<[f64; CHANNELS], MAX_PERIOD>,
    tap: Crossfade<usize>,
}

impl<const CHANNELS: usize> Delay<CHANNELS>
where
    [f64; CHANNELS]: Default,
{
    fn reset(&mut self) {
        self.history.reset();
        self.tap = Crossfade::default();
    }

    fn read(&mut self, frame: [f64; CHANNELS], delay: usize, rate: f64) -> [f64; CHANNELS] {
        self.history.push(frame);
        let (a, b, mix) = self.tap.advance(delay, rate);
        let first = self.history.at(a);
        if a == b {
            return first;
        }
        let second = self.history.at(b);
        let mix = airwindows_dsp::math::smoothstep(mix);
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
    input: Delay<2>,
    second: Delay<4>,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.upper = Interpolator::default();
        self.lower = Interpolator::default();
        self.input.reset();
        self.second.reset();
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
        let [high, upper, mid, lower, bass] = params.map(f64::from);
        let scale = airwindows_dsp::math::scale(rate);
        let upper = Timing::new(upper / scale);
        let lower = Timing::new(lower.powi(2) / scale);
        for (l, r) in left.iter_mut().zip(right) {
            let raw = [*l, *r];
            let input = self.noise.input(*l, *r);
            let low_mid = self
                .upper
                .sample_at_rate::<true>(input, upper.step, upper.trim, rate);
            let dry = self.input.read(raw, upper.delay, rate);
            let low = self
                .lower
                .sample_at_rate::<true>(low_mid, lower.step, lower.trim, rate);

            // The second pre-delay carries both the original input and
            // the first low band. Apply gains on read, avoiding the
            // upstream division by Mid and gain-sensitive queued audio.
            let [dl, dr, ml, mr] =
                self.second
                    .read([dry[0], dry[1], low_mid[0], low_mid[1]], lower.delay, rate);
            let dry = [dl, dr];
            let middle = [ml, mr];
            let frame = std::array::from_fn(|i| {
                2. * (dry[i] * high + middle[i] * (mid - high) + low[i] * (bass - mid))
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}

#[test]
fn equal_gains_use_the_actual_crossover_predelays() {
    for rate in [44100., 48000., 96000., 192000.] {
        for (upper, lower) in [(1., 1.), (0.75, 0.25), (0., 0.)] {
            let mut state = State::default();
            let scale = airwindows_dsp::math::scale(rate);
            let delay = Timing::new(upper / scale).delay + Timing::new(lower * lower / scale).delay;
            let mut left = vec![0.; delay + 32];
            let mut right = left.clone();
            left[0] = 0.25;
            right[0] = -0.125;
            state.render(
                Precision::Double,
                rate,
                &[0.5, upper as f32, 0.5, lower as f32, 0.5],
                &mut left,
                &mut right,
            );
            assert_eq!(DESCRIPTOR.latency_at(rate), 0);
            for (i, (l, r)) in left.into_iter().zip(right).enumerate() {
                let expected = if i == delay { 0.25 } else { 0. };
                assert_eq!([l, r], [expected, -0.5 * expected]);
            }
        }
    }
}

#[test]
fn delay_edits_use_live_history() {
    let mut band = Delay::<2>::default();
    for i in 0..MAX_PERIOD {
        band.read([if i % 2 == 0 { 0.25 } else { -0.25 }; 2], 0, 48000.);
    }
    let first = band.read([0.25; 2], 1, 48000.);
    assert!((first[0] - 0.25).abs() < 0.006);
    for _ in 0..100 {
        let next = band.read([-0.25; 2], 1, 48000.);
        assert!(next[0].abs() <= 0.25);
    }
}
