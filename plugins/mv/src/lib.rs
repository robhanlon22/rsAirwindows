//! MV · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, noise,
    reverb::mv::{Cascade, Settings},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    cascade: Cascade,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.cascade.reset();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: airwindows_dsp::Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(params);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let wet = self.cascade.process(dry, &settings);
            let mixed = airwindows_dsp::math::mix(dry, wet, settings.wet);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
