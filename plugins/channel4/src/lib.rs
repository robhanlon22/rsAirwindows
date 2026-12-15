//! Channel4 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::channel;
use airwindows_dsp::{Descriptor, Kernel, Menu, Parameter, Precision, math, noise};

const MODES: Menu = Menu::new(&["Neve", "API", "SSL"]);

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Channel4",
    "rscha4",
    &[
        Parameter::new("Console Type", 0.0).menu(MODES),
        Parameter::new("Drive", 0.0)
            .curve(|x| (x * 100.0).trunc())
            .unit("%"),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    bank: usize,
    bass: [[f64; 2]; 2],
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
        let &[desk, drive] = params;
        let scale = math::scale(rate);
        let model = channel::Model::new(MODES.index(desk), scale);
        let density = f64::from(drive).powf(2.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let bank = self.bank;
            self.bank ^= 1;
            let output = std::array::from_fn(|i| {
                let bass = &mut self.bass[bank][i];
                let dry = channel::highpass(input[i], bass, model.bass);
                let driven = channel::rectifier(dry, density);
                let limited = channel::limit(driven, self.previous[i], model.slew / scale);
                self.previous[i] = limited;
                let sample = limited;
                let error = if precision.is_single() {
                    sample - f64::from(sample as f32)
                } else {
                    0.0
                };
                const OLD: f64 = 0.6180339887498949;
                self.error[bank][i] = self.error[bank][i] * OLD + error * (1.0 - OLD);
                sample + self.error[bank][i]
            });
            [*l, *r] = output;
        }
    }
}
