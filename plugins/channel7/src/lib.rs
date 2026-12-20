//! Channel7 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::channel, noise};
use metadata::MODES;

type Clocked = channel::Clocked<State, 3>;
airwindows_dsp::plugin!(stereo,airwindows_dsp::ramp::Continuous<Clocked,3,0b110>,metadata::METADATA);

#[derive(Default, Clone)]
struct State {
    noise: noise::Stereo,
    bank: usize,
    bass: [[f64; 2]; 2],
    previous: [f64; 2],
}

impl airwindows_dsp::filters::menu::Select for State {
    const MODES: airwindows_dsp::Menu = MODES;
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[desk, drive, output] = params;
        let trim = f64::from(output);
        let model = channel::Model::new(MODES.index(desk));
        let drive = channel::Drive::new(drive);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let bank = self.bank;
            self.bank ^= 1;
            let output = std::array::from_fn(|i| {
                let bass = &mut self.bass[bank][i];
                let dry = channel::highpass(input[i], bass, model.bass);
                let driven = drive.saturate(dry);
                let limited = channel::limit(driven, self.previous[i], model.slew);
                self.previous[i] = limited;
                limited * trim
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
