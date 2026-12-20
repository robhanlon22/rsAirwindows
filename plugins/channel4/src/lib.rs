//! Channel4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::channel, noise};
use metadata::MODES;

type Clocked = channel::Clocked<State, 2>;
airwindows_dsp::plugin!(stereo,airwindows_dsp::ramp::Continuous<Clocked,2,0b10>,metadata::METADATA);

#[derive(Default, Clone)]
struct State {
    noise: noise::Stereo,
    bank: usize,
    bass: [[f64; 2]; 2],
    previous: [f64; 2],
    error: [[f64; 2]; 2],
}

impl airwindows_dsp::filters::menu::Select for State {
    const MODES: airwindows_dsp::Menu = MODES;
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        const OLD: f64 = 0.6180339887498949;
        let &[desk, drive] = params;
        let model = channel::Model::new(MODES.index(desk));
        let density = f64::from(drive).powf(2.0);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let bank = self.bank;
            self.bank ^= 1;
            let output = std::array::from_fn(|i| {
                let bass = &mut self.bass[bank][i];
                let dry = channel::highpass(input[i], bass, model.bass);
                let driven = channel::rectifier(dry, density);
                let limited = channel::limit(driven, self.previous[i], model.slew);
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
