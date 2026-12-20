//! Galactic3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision, math, noise,
    resample::WetClock,
    reverb::{
        Clock, Resampler,
        galactic::{Galactic, Settings},
    },
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    room: Galactic,
    interpolation: WetClock,
    blend: airwindows_dsp::ramp::Control,
    resampler: Resampler,
    previous_sum: [f64; 2],
    noise: noise::Stereo,
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.room.reset();
        self.interpolation = WetClock::default();
        self.blend = Default::default();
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
        let settings = Settings::new([replace, brightness, detune, size, mix]);
        let step = f64::from(derez).clamp(0.0005, 1.0);
        let clock = Clock::legacy(1.0 / f64::from((1.0 / step) as i32));
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            if let Some(send) = self.interpolation.input(dry, sample_rate) {
                let input = self.room.input(send, &settings);
                if let Some(sum) = self.resampler.accumulate(input, &clock) {
                    // Galactic3 sums two consecutive tank inputs without averaging.
                    let send = std::array::from_fn(|ch| sum[ch] + self.previous_sum[ch]);
                    self.previous_sum = sum;
                    self.resampler.push(self.room.tick(send, &settings));
                }
                let frame = self.resampler.interpolate(&clock, 0.125);
                self.interpolation.push(self.room.filter(frame, &settings));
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
