//! SmoothEQ3 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "SmoothEQ3",
    "rssme3",
    &[
        Parameter::new("High", 0.5),
        Parameter::new("Mid", 0.5),
        Parameter::new("Bass", 0.5),
    ],
);

use crate::filters::crossover::{Crossover, OnePole, Tuning, cubic_gain, pole};

#[derive(Default)]
struct State {
    stages: [Crossover<2>; 1],
    finish: OnePole<2>,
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
        let [treble, mid, bass] = params.map(cubic_gain);
        let levels = [treble, mid];
        let frequencies = [4000.0 / rate, 200.0 / rate];
        let poles = frequencies.map(pole);
        let tuning = [Tuning::new(frequencies, [1.0; 2])];
        for (l, r) in left.iter_mut().zip(right) {
            let mut frame = self.noise.input(*l, *r);
            for (stage, coefficients) in self.stages.iter_mut().zip(&tuning) {
                frame = stage.split::<false>(frame, coefficients).mix(levels, bass);
            }
            frame = self.finish.split(frame, poles).mix(levels, bass);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
