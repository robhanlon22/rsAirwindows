//! DubPlate2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "DubPlate2",
    "rsdplu",
    &[
        Parameter::new("Input", 0.5),
        Parameter::new("Treble", 0.5),
        Parameter::new("Bass", 0.5),
    ],
);

use crate::{
    filters::baxandall::{Shelves, Tone},
    groove::{Cutter, Settings},
};
use std::f64::consts::FRAC_PI_2;

#[derive(Default)]
struct State {
    tone: Tone,
    cutter: Cutter,
    noise: crate::noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [input, treble, bass] = params.map(f64::from);
        let gain = (input * 2.0).powf(2.0);
        let tone = Shelves::quadratic(rate, treble, bass);
        let scale = crate::math::scale(rate);
        let settings = Settings {
            side: 0.01862 / scale,
            mid: 0.01102 / scale,
            slew: [0.1442 / scale, 0.0274 / scale],
            blend: [0.5; 2],
        };
        for (l, r) in left.iter_mut().zip(right) {
            let encoded = self
                .noise
                .input(*l, *r)
                .map(|x| (x * gain).clamp(-FRAC_PI_2, FRAC_PI_2).sin());
            let decoded = self
                .tone
                .process::<false>(encoded, &tone)
                .map(|x| x.clamp(-0.99999, 0.99999).asin());
            let frame = self.cutter.process(decoded, &settings);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
