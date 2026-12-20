//! Galactic · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise,
    reverb::galactic::{Galactic, Settings},
};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = airwindows_dsp::ramp::Continuous<
    airwindows_dsp::resample::Calibrated<State, 5, airwindows_dsp::reverb::galactic::Dry>,
    5,
    0b10000,
>;

#[derive(Debug, Default)]
struct State {
    room: Galactic,
    noise: noise::Stereo,
}

impl Kernel<5> for State {
    fn reset(&mut self) {
        self.room.reset();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = Settings::new(*params);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let input = self.room.input(dry, &settings);
            let wet = self.room.tick(input, &settings);
            let wet = self.room.filter(wet, &settings);
            let mixed = math::mix(dry, wet, settings.wet);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
