//! DeRez · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    de_rez::{Reducer, Settings},
    noise,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DeRez",
    "rsderz",
    &[Parameter::new("Rate", 1.0), Parameter::new("Rez", 1.0)],
);

#[derive(Debug, Default)]
struct State {
    reducer: Reducer,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [rate, resolution] = *params;
        let settings = Settings::new(rate, resolution, sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            // Keep digital silence at reduced resolution. Even tiny noise
            // would otherwise round away from zero to a full quantizer step.
            let input = if resolution == 1.0 {
                self.noise.input(*l, *r)
            } else {
                [*l, *r]
            };
            let held = self.reducer.sample_and_hold(input, &settings);
            [*l, *r] = self.noise.output(self.reducer.quantize(held), precision);
        }
    }
}
