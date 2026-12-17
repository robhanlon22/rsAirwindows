//! Density · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, console, math, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    bass: [[f64; 2]; 2],
    bank: usize,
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
        let [drive, cutoff, trim, wet] = params.map(f64::from);
        let amount = cutoff.powf(3.0) / math::scale(rate);
        let curve = console::curve::Density::new(drive);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.high_gain_input(*l, *r);
            let bass = &mut self.bass[self.bank];
            self.bank ^= 1;
            let processed = std::array::from_fn(|i| {
                let x = console::channel::highpass(input[i], &mut bass[i], amount);
                curve.process(x) * trim
            });
            let output = math::mix(input, processed, wet);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
