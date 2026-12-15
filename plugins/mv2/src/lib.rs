//! MV2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, noise,
    reverb::mv::{Cascade, Settings},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "MV2",
    "rsmvmw",
    &[
        Parameter::new("Depth", 0.5),
        Parameter::new("Bright", 0.5),
        Parameter::new("Regen", 0.5),
        Parameter::new("Output", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    cascade: Cascade,
    noise: noise::Stereo,
    interpolation: airwindows_dsp::resample::Interpolator,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.cascade.reset();
        self.noise = noise::Stereo::default();
        self.interpolation = airwindows_dsp::resample::Interpolator::default();
    }

    fn render(
        &mut self,
        precision: airwindows_dsp::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(params);
        self.interpolation
            .configure(airwindows_dsp::math::scale(sample_rate));
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                self.interpolation
                    .push(self.cascade.process(dry, &settings));
            }
            let wet = self.interpolation.frame();
            let mixed = airwindows_dsp::math::mix(dry, wet, settings.wet);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
