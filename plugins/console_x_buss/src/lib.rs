//! ConsoleXBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{buss, curve, x},
    noise, ramp,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::console::Strip<State, 37, { (1 << 37) - 1 - (3 << 6) - (3 << 14) }>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    cuts: buss::Cuts,
    mixer: x::Mixer,
    noise: noise::Stereo,
}

impl Kernel<37> for State {
    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 37],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let span = ramp::Span::take(&mut self.block_tail, left.len());
        self.cuts.tune_x(params[0], params[1], sample_rate);
        let block = self.mixer.prepare(sample_rate, params);
        for (l, r, ramp) in span.frames(left, right) {
            let input =
                self.cuts
                    .process_x(buss::Stage::Input, self.noise.high_gain_input(*l, *r), ramp);
            let decoded = input.map(|x| curve::power_decode(x) * 1.618033988749895);
            let mixed = self.mixer.process_buss(decoded, ramp, &block, |bands| {
                self.cuts.process_x(buss::Stage::Middle, bands, ramp)
            });
            let filtered = self.cuts.process_x(buss::Stage::Output, mixed, ramp);
            [*l, *r] = self.noise.dither_both(filtered, precision);
        }
    }
}

#[test]
fn the_filter_settles_after_the_fader_closes() {
    airwindows_validation::checks::assert_console_x_fade::<State>();
}
