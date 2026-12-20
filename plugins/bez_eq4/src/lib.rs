//! BezEQ4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Calibrated<State, 8>, 8, 0b00001111>,
    metadata::METADATA
);

use airwindows_dsp::bez_eq::{Crossover, Equalizer};

#[derive(Default)]
struct State(Equalizer);

// The treble term contains the unfiltered signal. Each four-band
// pass applies its high gain once, independently of the split points.
impl airwindows_dsp::resample::Direct<8> for State {
    fn direct(input: [f64; 2], params: &[f32; 8]) -> [f64; 2] {
        let level = f64::from(params[0]);
        let gain = (((level + 0.5).powf(3.) + 2.) * 0.3333333).powi(3);
        input.map(|x| x * gain)
    }
}

impl Kernel<8> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 8],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [high, upper, lower, bass, a, b, c, d] = params.map(f64::from);
        let scale = math::scale(rate);
        let gains =
            [high, upper, lower, bass].map(|level| ((level + 0.5).powf(3.0) + 2.0) * 0.3333333);
        let [a, b, c, d] = [a - 0.3, b - 0.5, c - 0.7, d - 0.9];
        let high = 0.75 + a * 0.25;
        let low = 0.25 + d * 0.25;
        let mid = (high + low + b + c) * 0.25;
        let crossovers = [(high, b - a), (mid, c - b), (low, d - c)].map(|(frequency, width)| {
            Crossover::short_cycle(frequency / scale, 0.84 + width * 0.1666666)
        });
        self.0.process(precision, &crossovers, gains, left, right);
    }
}
