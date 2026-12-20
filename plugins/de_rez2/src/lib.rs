//! DeRez2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    de_rez::{Capture, Reducer, Settings},
    noise, resample,
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<
    resample::Calibrated<State, 4, resample::Linear<3>, 44100, Capture<resample::Blend<3>>>,
    4,
    0b1000,
>;

#[derive(Debug, Default)]
struct State {
    reducer: Reducer,
    hardness: airwindows_dsp::ramp::Control,
    noise: noise::Stereo,
}

// Hard crossfades between linear and μ-law quantization. Only the μ-law
// branch limits the input, so the linear branch can exceed full scale.
fn compress(sample: f64, hard: f64) -> f64 {
    let magnitude = sample.abs().min(1.0);
    let compressed = (1.0 + 255.0 * magnitude).ln() / 256.0_f64.ln();
    sample * hard + compressed.copysign(sample) * (1.0 - hard)
}

fn expand(sample: f64, hard: f64) -> f64 {
    let magnitude = sample.abs().min(1.0);
    let expanded = (256.0_f64.powf(magnitude) - 1.0) / 255.0;
    sample * hard + expanded.copysign(sample) * (1.0 - hard)
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [rate, resolution, hard, _] = *params;
        let settings = Settings::new(rate, resolution, sample_rate);
        let hard = f64::from(hard);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = [*l, *r];
            let previous = self.reducer.previous_input();
            let held = self.reducer.sample_and_hold(dry, &settings);
            let hard = self.hardness.at_rate(hard, sample_rate);
            let softened =
                airwindows_dsp::math::mix(held, previous, self.reducer.transition() * (1. - hard));
            let compressed = softened.map(|x| compress(x, hard));
            let quantized = self.reducer.quantize(compressed);
            let expanded = quantized.map(|x| expand(x, hard));
            [*l, *r] = self.noise.output(expanded, precision);
        }
    }
}
