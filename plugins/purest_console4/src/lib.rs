//! PurestConsole4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console::purest, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 4, 1>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    strips: [purest::Strip; 2],
}

impl Kernel<4> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[mode, smooth, pan, fader] = params;
        let timing = purest::timing(rate, smooth);
        for strip in &mut self.strips {
            strip.prepare(rate);
        }
        let target = purest::pan(f64::from(fader), pan);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| {
                self.strips[i].process(input[i], f64::from(mode), &timing, target[i])
            });
            [*l, *r] = self.noise.output_decorrelated(output, precision);
        }
    }
}
