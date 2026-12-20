//! RingModulatorMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    MonoKernel, Precision, math, noise, ramp,
    ring::{Carrier, Mix},
};

airwindows_dsp::plugin!(mono, ramp::Continuous<State, 3>, metadata::METADATA);

#[derive(Debug)]
struct State {
    carrier: Carrier,
    seed: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            carrier: Default::default(),
            seed: 123_456_789,
        }
    }
}

impl MonoKernel<3> for State {
    fn render_mono(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 3],
        samples: &mut [f64],
    ) {
        let [frequency, soar, mix] = params.map(f64::from);
        let delta = frequency.powf(5.);
        let scale = math::scale(rate);
        let mix = Mix::new(soar, mix);
        for sample in samples {
            let mut output = self.carrier.process(*sample, delta / scale, mix);
            noise::xorshift(&mut self.seed);
            noise::dither(&mut output, self.seed, 5.5e-36);
            *sample = output;
        }
    }
}
