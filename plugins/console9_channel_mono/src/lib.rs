//! Console9ChannelMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    MonoKernel, Precision,
    console::{curve, strip::LinearControl},
    noise, ramp,
};

airwindows_dsp::plugin!(mono, State, metadata::METADATA);

#[derive(Debug)]
struct State {
    block_tail: usize,
    fader: LinearControl,
    fpd: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            block_tail: 0,
            fader: LinearControl::default(),
            fpd: 123456789,
        }
    }
}

impl MonoKernel<1> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render_mono(
        &mut self,
        _precision: Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        samples: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, samples.len());
        self.fader.set(f64::from(params[0]) * 2.0);
        for (sample, ramp) in span.mono_frames(samples) {
            let input = noise::denormal(*sample, self.fpd);
            let gain = self.fader.gain(ramp) * 0.763932022500211;
            let mut output = curve::scaled_encode(input * gain);
            noise::xorshift(&mut self.fpd);
            noise::dither(&mut output, self.fpd, 5.5e-36);
            *sample = output;
        }
    }
}
