//! Galactic · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise,
    resample::WetClock,
    reverb::galactic::{Galactic, Settings},
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    room: Galactic,
    interpolation: WetClock,
    blend: airwindows_dsp::ramp::Control,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.room.reset();
        self.interpolation = WetClock::default();
        self.blend = Default::default();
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
        let settings = Settings::new(*params);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if let Some(send) = self.interpolation.input(dry, sample_rate) {
                let input = self.room.input(send, &settings);
                let wet = self.room.tick(input, &settings);
                self.interpolation.push(self.room.filter(wet, &settings));
            }
            let mixed = math::mix(
                dry,
                self.interpolation.smooth(),
                self.blend.at_rate(settings.wet, sample_rate),
            );
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
