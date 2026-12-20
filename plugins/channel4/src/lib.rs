//! Channel4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::channel, math, noise};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    bank: usize,
    bass: [channel::Bass; 2],
    previous: [f64; 2],
    error: [[f64; 2]; 2],
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        const OLD: f64 = 0.6180339887498949;
        let &[desk, drive] = params;
        let scale = math::scale(rate);
        let model = channel::Model::new(MODES.index(desk), scale);
        let density = f64::from(drive).powf(2.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let bank = self.bank;
            self.bank ^= 1;
            let output = std::array::from_fn(|i| {
                let dry = self.bass[i]
                    .process(&model, |bass| channel::highpass(input[i], bass, model.bass));
                let driven = channel::rectifier(dry, density);
                let limited = channel::limit(driven, self.previous[i], model.slew / scale);
                self.previous[i] = limited;
                let sample = limited;
                let error = if precision.is_single() {
                    sample - f64::from(sample as f32)
                } else {
                    0.0
                };
                self.error[bank][i] = self.error[bank][i] * OLD + error * (1.0 - OLD);
                sample + self.error[bank][i]
            });
            [*l, *r] = output;
        }
    }
}
