//! Console4Buss · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    gain: console::Chase,
    previous: airwindows_dsp::delay::TapHistory<1, 2, 8>,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        self.gain.set_at(f64::from(params[0]), rate, 44_100.);
        self.previous.prepare(math::scale(rate));
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let gain = self.gain.advance();
            let signal = input.map(|x| x * gain);
            self.previous.push(signal);
            let previous = self.previous.frames().next().expect("one slope tap");
            let output = std::array::from_fn(|i| {
                let driven = signal[i];
                let slew = (driven - previous[i]).abs().min(1.);
                driven + console::curve::cubic(driven) * (1.0 - slew)
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
