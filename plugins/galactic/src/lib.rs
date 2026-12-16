//! Galactic · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise,
    resample::Interpolator,
    reverb::galactic::{Galactic, Settings},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    room: Galactic,
    interpolation: Interpolator,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.room.reset();
        self.interpolation = Interpolator::default();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(sample_rate);
        let settings = Settings::new(*params, scale);
        self.interpolation.configure(scale);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let input = self.room.input(dry, &settings, self.noise.left);
            if self.interpolation.advance() {
                self.interpolation.push(self.room.tick(input, &settings));
            }
            let mixed = self.room.output(dry, self.interpolation.frame(), &settings);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
