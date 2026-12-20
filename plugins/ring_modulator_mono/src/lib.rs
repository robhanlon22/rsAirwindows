//! RingModulatorMono · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    MonoKernel, Precision, math, noise, ramp,
    ring::{Carrier, Mix},
};

airwindows_dsp::plugin!(mono, State, metadata::METADATA);

#[derive(Debug)]
struct State {
    block_tail: usize,
    carrier: Carrier,
    increment: ramp::Targets<1>,
    seed: u32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            block_tail: 0,
            carrier: Default::default(),
            increment: Default::default(),
            seed: 123_456_789,
        }
    }
}

impl MonoKernel<3> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render_mono(
        &mut self,
        _precision: Precision,
        rate: f64,
        params: &[f32; 3],
        samples: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, samples.len());
        let [frequency, soar, mix] = params.map(f64::from);
        let increment = self.increment.update_in(span, [frequency.powf(5.)]);
        let scale = math::scale(rate);
        let mix = Mix::new(soar, mix);
        for (sample, step) in span.mono_frames(samples) {
            let [delta] = increment.at_or_hold(step);
            let mut output = self.carrier.process(*sample, delta / scale, mix);
            noise::xorshift(&mut self.seed);
            noise::dither(&mut output, self.seed, 5.5e-36);
            *sample = output;
        }
    }
}
