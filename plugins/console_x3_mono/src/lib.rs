//! ConsoleX3Mono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{MonoKernel, Precision, console::x3::Strip, noise};

airwindows_dsp::plugin!(
    mono,
    airwindows_dsp::ramp::Continuous<
        airwindows_dsp::resample::Serial<State, 21, 96000>,
        21,
        0b10100011100011110000,
    >,
    metadata::METADATA
);

const INITIAL_SEED: u32 = 123_456_789;

struct State {
    strip: Strip<1>,
    seed: u32,
}
impl Default for State {
    fn default() -> Self {
        Self {
            strip: Default::default(),
            seed: INITIAL_SEED,
        }
    }
}
impl MonoKernel<21> for State {
    fn reset(&mut self) {
        self.strip.reset();
        self.seed = INITIAL_SEED;
    }

    fn render_mono(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 21],
        samples: &mut [f64],
    ) {
        let [controls @ .., fader] = *params;
        let settings =
            self.strip
                .prepare(rate, &controls, [f64::from(fader).powf(2.0); 2], [samples]);
        for x in samples {
            let input = noise::high_gain_denormal(*x, self.seed);
            [*x] = self.strip.process([input], &settings);
            // The mono processor adds its tiny dither in both host formats.
            noise::xorshift(&mut self.seed);
            noise::dither(x, self.seed, 3.553e-44);
        }
    }
}
