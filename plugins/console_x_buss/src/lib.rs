//! ConsoleXBuss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    console::{buss, curve, x},
    noise, ramp,
};

airwindows_dsp::plugin!(stereo, airwindows_dsp::console::Strip<State, 37, { (1 << 37) - 1 }>, metadata::METADATA; editor = airwindows_editor::EDITOR);

#[derive(Debug, Default)]
struct State {
    block_tail: usize,
    cuts: buss::Cuts,
    mixer: x::Mixer,
    noise: noise::Stereo,
}

impl State {
    #[inline]
    fn process(
        &mut self,
        raw: [f64; 2],
        ramp: ramp::Ramp,
        gains: x::Gains,
        block: &x::Block,
        precision: Precision,
    ) -> [f64; 2] {
        let input = self.cuts.process_x(
            buss::Stage::Input,
            self.noise.high_gain_input(raw[0], raw[1]),
            ramp,
        );
        let decoded = input.map(|x| curve::power_decode(x) * std::f64::consts::GOLDEN_RATIO);
        let mixed = self.mixer.process_buss(decoded, gains, block, |bands| {
            self.cuts.process_x(buss::Stage::Middle, bands, ramp)
        });
        let filtered = self.cuts.process_x(buss::Stage::Output, mixed, ramp);
        self.noise
            .dither_both(airwindows_dsp::console::meter::sample(filtered), precision)
    }
}

impl Kernel<37> for State {
    const GROUP_TICKS: bool = true;

    fn set_block_tail(&mut self, frames: usize) {
        self.block_tail = frames;
    }

    fn render_ticks(
        &mut self,
        rate: f64,
        params: &[f32; 37],
        left: &mut [f64],
        right: &mut [f64],
        changed: bool,
    ) {
        if !changed {
            return self.render(Precision::Double, rate, params, left, right);
        }
        self.cuts.tune_x::<false>(params[0], params[1], rate);
        let block = self.mixer.prepare(rate, params);
        let gains = self.mixer.gains(ramp::Ramp::END);
        for (index, (l, r)) in left.iter_mut().zip(right).enumerate() {
            if index == 1 {
                self.cuts.settle_x();
            }
            [*l, *r] = self.process([*l, *r], ramp::Ramp::END, gains, &block, Precision::Double);
        }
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
        if left.len() == 1 && span.partial_end().is_none() {
            self.cuts.tune_x::<false>(params[0], params[1], sample_rate);
        } else {
            self.cuts.tune_x::<true>(params[0], params[1], sample_rate);
        }
        let block = self.mixer.prepare(sample_rate, params);
        for (l, r, ramp) in span.frames(left, right) {
            let gains = self.mixer.gains(ramp);
            [*l, *r] = self.process([*l, *r], ramp, gains, &block, precision);
        }
    }
}

#[test]
fn the_filter_settles_after_the_fader_closes() {
    airwindows_validation::checks::assert_console_x_fade::<State>();
}
