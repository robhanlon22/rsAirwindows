//! Mackity · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::Lowpass;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, console, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Mackity",
    "rsmkty",
    &[
        Parameter::new("In Trim", 0.1),
        Parameter::new("Out Pad", 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    pre: Lowpass,
    post: Lowpass,
    low: [f64; 2],
    dc: [f64; 2],
}

fn highpass(input: [f64; 2], bass: &mut [f64; 2], amount: f64) -> [f64; 2] {
    std::array::from_fn(|i| {
        if bass[i].abs() < 1.18e-37 {
            bass[i] = 0.0;
        }
        console::channel::highpass(input[i], &mut bass[i], amount)
    })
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
        let [drive, pad] = params.map(f64::from);
        let gain = console::mackity_gain(drive);
        let scale = math::scale(rate);
        let cutoff = 19160.0 / rate;
        self.pre.tune(cutoff, 0.431684981684982);
        self.post.tune(cutoff, 1.1582298);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let high = highpass(input, &mut self.low, 0.001860867 / scale);
            let driven = self.pre.filter(high.map(|x| x * gain));
            let shaped = self.post.filter(driven.map(console::mackity_saturate));
            let output = highpass(shaped, &mut self.dc, 0.000287496 / scale).map(|x| x * pad);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
