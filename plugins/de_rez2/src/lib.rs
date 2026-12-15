//! DeRez2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    de_rez::{Reducer, Settings},
    noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DeRez2",
    "rseerz",
    &[
        Parameter::new("Rate", 1.0),
        Parameter::new("Rez", 1.0),
        Parameter::new("Hard", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    reducer: Reducer,
    last_held: [f64; 2],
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

impl State {
    fn soften_transitions(&mut self, held: [f64; 2], previous: [f64; 2], hard: f64) -> [f64; 2] {
        let last = std::mem::replace(&mut self.last_held, held);
        std::array::from_fn(|ch| {
            if held[ch] == last[ch] {
                held[ch]
            } else {
                held[ch] * hard + previous[ch] * (1.0 - hard)
            }
        })
    }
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
        let [rate, resolution, hard, wet] = *params;
        let settings = Settings::new(rate, resolution, sample_rate);
        let hard = f64::from(hard);
        let wet = f64::from(wet);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let previous = self.reducer.previous_input();
            let held = self.reducer.sample_and_hold(dry, &settings);
            let softened = self.soften_transitions(held, previous, hard);
            let compressed = softened.map(|x| compress(x, hard));
            let quantized = self.reducer.quantize(compressed);
            let expanded = quantized.map(|x| expand(x, hard));
            [*l, *r] = self
                .noise
                .output(airwindows_dsp::math::mix(dry, expanded, wet), precision);
        }
    }
}
