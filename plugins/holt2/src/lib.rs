//! Holt2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, filters::holt::Cascade, math, noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Holt2",
    "rsholu",
    &[
        Parameter::new("Freq", 1.0),
        Parameter::new("Reso", 0.5),
        Parameter::new("Poles", 1.0).linear(0.0, 8.0),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    noise: noise::Stereo,
    forecast: Cascade<8>,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [frequency, resonance, poles, output, wet] = params.map(f64::from);
        self.forecast
            .tune(frequency, resonance * 0.15 + 0.12, poles, 0.0, left.len());
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = self.forecast.process(dry).map(|x| x * output);
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}
