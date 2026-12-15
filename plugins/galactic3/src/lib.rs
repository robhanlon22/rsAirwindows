//! Galactic3 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, math, noise,
    reverb::{
        Clock, Resampler,
        galactic::{Galactic, Settings},
    },
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Galactic3",
    "rsgalc",
    &[
        Parameter::new("Replace", 0.5),
        Parameter::new("Brightns", 0.5),
        Parameter::new("Detune", 0.5),
        Parameter::new("Derez", 1.0),
        Parameter::new("Bigness", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Debug, Default)]
struct State {
    room: Galactic,
    resampler: Resampler,
    previous_sum: [f64; 2],
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.room.reset();
        self.resampler = Resampler::default();
        self.previous_sum = [0.0; 2];
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[replace, brightness, detune, derez, size, mix] = params;
        let scale = math::scale(sample_rate);
        let settings = Settings::new([replace, brightness, detune, size, mix], scale);
        let step = (f64::from(derez) / scale).clamp(0.0005, 1.0);
        let clock = Clock::legacy(1.0 / f64::from((1.0 / step) as i32));
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let input = self.room.input(dry, &settings, self.noise.left);
            if let Some(sum) = self.resampler.accumulate(input, &clock) {
                // Galactic3 sums two consecutive tank inputs without averaging.
                let send = std::array::from_fn(|ch| sum[ch] + self.previous_sum[ch]);
                self.previous_sum = sum;
                self.resampler.push(self.room.tick(send, &settings));
            }
            let frame = self.resampler.interpolate(&clock, 0.125);
            let mixed = self.room.output(dry, frame, &settings);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
