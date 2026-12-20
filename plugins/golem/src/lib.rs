//! Golem · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::{History, Tap},
    noise,
};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    delay: History<[f64; 2], 3072>,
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
        rate: f64,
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
        let tap = Tap::aligned(offset.abs(), offset.abs().fract(), 1., rate);
        for (l, r) in left.iter_mut().zip(right) {
            let [a, b] = self.noise.input(*l, *r);
            let a = if invert { -a } else { a };
            let pair = [a * left_gain, b * right_gain];
            // Both microphones keep their own history when Offset passes zero.
            self.delay.push(pair);
            let past = tap.read(|age| self.delay.at(age)[delayed]);
            let frame = [past + pair[1 - delayed]; 2];
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
