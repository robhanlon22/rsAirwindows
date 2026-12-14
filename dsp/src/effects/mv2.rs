//! MV2 · Airwindows (MIT)
use crate::{
    noise,
    reverb::mv::{Cascade, Settings},
    Descriptor, Kernel, Parameter,
};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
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
    interpolation: crate::resample::Interpolator,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.cascade.reset();
        self.noise = noise::Stereo::default();
        self.interpolation = crate::resample::Interpolator::default();
    }

    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(params);
        self.interpolation
            .configure(crate::math::scale(sample_rate));
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if self.interpolation.advance() {
                self.interpolation
                    .push(self.cascade.process(dry, &settings));
            }
            let wet = self.interpolation.frame();
            let mixed = crate::math::mix(dry, wet, settings.wet);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
