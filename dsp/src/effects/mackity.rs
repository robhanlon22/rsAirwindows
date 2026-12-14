//! Mackity · Airwindows (MIT)
use crate::console::Lowpass;
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Mackity",
    "rsmkty",
    &[
        Parameter::new("In Trim", 0.1),
        Parameter::new("Out Pad", 1.0),
    ],
);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    pre: Lowpass,
    post: Lowpass,
    low: [f64; 2],
    dc: [f64; 2],
}

fn saturate(sample: f64) -> f64 {
    let x = sample.clamp(-1.0, 1.0);
    x - x.powf(5.0) * 0.1768
}

fn highpass(input: [f64; 2], bass: &mut [f64; 2], amount: f64) -> [f64; 2] {
    std::array::from_fn(|i| {
        if bass[i].abs() < 1.18e-37 {
            bass[i] = 0.0;
        }
        crate::console::channel::highpass(input[i], &mut bass[i], amount)
    })
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [drive, pad] = params.map(f64::from);
        let gain = drive * 10.0;
        let gain = gain * gain;
        let scale = crate::math::scale(rate);
        let cutoff = 19160.0 / rate;
        self.pre.tune(cutoff, 0.431684981684982);
        self.post.tune(cutoff, 1.1582298);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let high = highpass(input, &mut self.low, 0.001860867 / scale);
            let driven = self.pre.filter(high.map(|x| x * gain));
            let shaped = self.post.filter(driven.map(saturate));
            let output = highpass(shaped, &mut self.dc, 0.000287496 / scale).map(|x| x * pad);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
