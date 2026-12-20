//! BeziCompMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    MonoKernel,
    bezi::{Compression, TimedEnvelope},
    clip::TimedClipOnly2,
    noise,
};

airwindows_dsp::plugin!(mono, airwindows_dsp::ramp::Continuous<State, 3, { u64::MAX }, airwindows_dsp::ramp::Reversible<0b010>>, metadata::METADATA);

#[derive(Debug)]
struct State {
    envelope: TimedEnvelope,
    clip: TimedClipOnly2,
    seed: u32,
}

const SEED: u32 = 123_456_789;

impl Default for State {
    fn default() -> Self {
        Self {
            envelope: TimedEnvelope::default(),
            clip: TimedClipOnly2::default(),
            seed: SEED,
        }
    }
}

impl MonoKernel<3> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            envelope: TimedEnvelope::prepared(c),
            clip: TimedClipOnly2::default(),
            seed: SEED,
        }
    }
    fn reset(&mut self) {
        self.envelope.reset();
        self.clip = Default::default();
        self.seed = SEED;
    }

    fn render_mono(
        &mut self,
        _precision: airwindows_dsp::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        samples: &mut [f64],
    ) {
        let settings = Compression::new(*params, sample_rate);
        self.clip.prepare(sample_rate);
        for sample in samples {
            let dry = noise::denormal(*sample, self.seed);
            let [compressed] = self.envelope.frame([dry], &settings);
            let mut output = self.clip.process(compressed);

            // BeziCompMono applies float dither in both precision modes.
            noise::xorshift(&mut self.seed);
            noise::dither(&mut output, self.seed, 5.5e-36);
            *sample = output;
        }
    }
}
