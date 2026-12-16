//! Golem · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Menu, Parameter, Precision, delay::History, noise};

const MODES: Menu = Menu::new(&["In/Mic", "Out/Mic", "In/DI", "Out/DI", "DefTime", "DefGain"]);

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Golem",
    "rsgolm",
    &[
        Parameter::new("Balance", 0.5).linear(-1.0, 1.0),
        Parameter::new("Offset", 0.5).linear(-1.0, 1.0),
        Parameter::new("Phase", 0.0).menu(MODES),
    ],
);

#[derive(Default)]
struct State {
    delay: History<[f64; 2], 1024>,
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.delay.reset();
        self.noise = Default::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[balance, offset, phase] = params;
        let mode = MODES.index(phase) + 1;
        let balance = if mode > 5 {
            0.0
        } else {
            (f64::from(balance) * 2.0 - 1.0) / 2.0
        };
        let left_gain = 0.5 - balance;
        let right_gain = 0.5 + balance;
        let invert = matches!(mode, 2 | 4);
        let range = match mode {
            1 | 2 => 30.0,
            3 | 4 => 700.0,
            _ => 0.0,
        };
        let offset = (f64::from(offset) * 2.0 - 1.0).powf(5.0) * range;
        let delayed = usize::from(offset < 0.);
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            let a = if invert { -a } else { a };
            let pair = [a * left_gain, b * right_gain];
            // Both microphones keep their own history when Offset passes zero.
            let past = self.delay.push_delayed(pair, offset.abs());
            let frame = [past[delayed] + pair[1 - delayed]; 2];
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
