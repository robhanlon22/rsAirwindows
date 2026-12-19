//! Console9Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{
        curve,
        strip::{LinearControl, Pan},
    },
    noise, ramp,
};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    pan: Pan,
    fader: LinearControl,
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        let [pan, fader] = params.map(f64::from);
        self.pan.set(pan);
        self.fader.set(fader * 2.0);
        for (l, r, ramp) in span.frames(left, right) {
            let input = self.noise.input(*l, *r);
            let gain = self.fader.gain(ramp) * 0.763932022500211;
            let output = self.pan.apply(input, gain, ramp).map(curve::scaled_encode);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
