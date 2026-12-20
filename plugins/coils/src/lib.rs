//! Coils · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    biquad::TransposedState,
    filters::{Bandpass, Coefficients},
    math, noise,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 3>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    core: [TransposedState; 2],
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [saturation, dc, wet] = params.map(f64::from);
        let boost = (1.0 - saturation.powf(2.0)).max(0.001);
        let offset = dc * 2.0 - 1.0;
        let bias = offset.sin();
        let tuning = Coefficients::tune::<Bandpass>(600.0 / rate, 0.023);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let processed = std::array::from_fn(|ch| {
                let core = self.core[ch].bandpass(dry[ch], tuning);
                let driven = (dry[ch] - core) / boost + offset;
                core + (driven.sin() - bias) * boost
            });
            [*l, *r] = self.noise.output(math::mix(dry, processed, wet), precision);
        }
    }
}
