//! Golem · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    delay::{DelayGrid, PreparedHistory, TapBank},
    noise,
    ramp::{Control, Crossfade},
};
use metadata::MODES;

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    grid: DelayGrid,
    // At most 700 design ticks plus the next tick and filter support.
    delay: PreparedHistory<[f64; 2], 3072>,
    balance: Control,
    position: Crossfade<(f64, bool)>,
    banks: [TapBank<1, 2>; 2],
    noise: noise::Stereo,
}

impl Kernel<3> for State {
    fn prepared(c: airwindows_dsp::Preparation) -> Self {
        Self {
            grid: Default::default(),
            delay: PreparedHistory::prepared(c),
            balance: Default::default(),
            position: Default::default(),
            banks: Default::default(),
            noise: Default::default(),
        }
    }

    fn reset(&mut self) {
        self.delay.reset();
        self.balance = Default::default();
        self.position = Default::default();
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
        let balance = if mode > 5 { 0.5 } else { f64::from(balance) };
        let invert = matches!(mode, 2 | 4);
        let range = match mode {
            1 | 2 => 30.0,
            3 | 4 => 700.0,
            _ => 0.0,
        };
        let offset = (f64::from(offset) * 2.0 - 1.0).powf(5.0) * range;
        let grid = self.grid.retune(rate);
        for (l, r) in left.iter_mut().zip(right) {
            // Both sides of a polarity or position fade need access to
            // both unweighted microphones, including before the edit.
            let microphones = self.noise.input(*l, *r);
            self.delay.push(microphones);
            let right_gain = self.balance.at_rate(balance, rate);
            let frame = self.position.render_with(
                (offset, invert),
                rate,
                &mut self.banks,
                |(offset, invert), bank| {
                    let delayed = usize::from(offset < 0.);
                    let distance = offset.abs();
                    let fraction = distance.fract();
                    let index = distance as usize;
                    let [a, b] = if let Some(ages) = grid.exact_pair(index) {
                        ages.map(|age| self.delay.at(age)[delayed])
                    } else {
                        let [a, b] = bank.sequence(grid, index);
                        let frames = self.delay.recorded();
                        [frames.channel(a, delayed), frames.channel(b, delayed)]
                    };
                    let mut pair = microphones;
                    pair[delayed] = a * (1. - fraction) + b * fraction;
                    let left = if invert { -pair[0] } else { pair[0] };
                    [left * (1. - right_gain) + pair[1] * right_gain; 2]
                },
            );
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
