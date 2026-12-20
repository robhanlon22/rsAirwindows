//! BezEQ3 · Airwindows (MIT)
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
        let gain = (((level + 0.5).powf(3.) + 3.) * 0.25).powi(3);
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
        let gains = [high, upper, lower, bass].map(|level| ((level + 0.5).powf(3.0) + 3.0) * 0.25);
        let a = 1.0 - (1.0 - a).powf(2.0) - 0.5;
        let b = b - 0.5;
        let c = c - 0.5;
        let d = d.powf(2.0) - 0.5;
        let speed = |x: f64| x.powf(1.618) / scale;
        let high = speed(0.75 + (a + a + a + b) * 0.125);
        let low = speed(0.25 + (c + d + d + d) * 0.125);
        let mid = speed(high * 0.5 + low * 0.5 + (b + c) * 0.125);
        let crossovers = [high, mid, low].map(Crossover::scaled_phase);
        self.0.process(precision, &crossovers, gains, left, right);
    }
}
