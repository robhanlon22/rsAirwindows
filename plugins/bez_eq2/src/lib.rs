//! BezEQ2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, bez_eq::Interpolator, delay::History, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

// Each crossover delays by strictly less than half a period.
const MAX_PERIOD: usize = 4096;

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
    low_mid: History<[f64; 2], { MAX_PERIOD / 2 }>,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.upper = Interpolator::default();
        self.lower = Interpolator::default();
        self.input.reset();
        self.low_mid.reset();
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

            // Store unscaled audio. A treble/mid ratio written here could
            // amplify an old sample by thousands when Mid rose from near zero.
            self.input.push(input);
            self.low_mid.push(low_mid);
            let dry = self.input.at(upper.delay + lower.delay);
            let body = self.low_mid.at(lower.delay);
            let frame = std::array::from_fn(|i| {
                let high = dry[i] - body[i];
                let middle = body[i] - low[i];
                low[i] * bass + middle * mid + high * treble
            });
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
