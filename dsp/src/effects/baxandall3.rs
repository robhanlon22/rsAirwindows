//! Baxandall3 · Airwindows (MIT)
use crate::filters::baxandall::{Shelves, Tone};
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Baxandall3",
    "rsbaxc",
    &[
        Parameter::new("Input", 0.5),
        Parameter::new("Treble", 0.5),
        Parameter::new("Bass", 0.5),
    ],
);

#[derive(Default)]
struct State {
    tone: Tone,
    noise: crate::noise::Stereo,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        use std::f64::consts::FRAC_PI_2;
        let [input, treble, bass] = params.map(f64::from);
        let gain = (input * 2.0).powf(2.0);
        let settings = Shelves::quadratic(sample_rate, treble, bass);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self
                .noise
                .input(*l, *r)
                .map(|x| (x * gain).clamp(-FRAC_PI_2, FRAC_PI_2).sin());
            let frame = self
                .tone
                .process::<false>(input, &settings)
                .map(|x| x.clamp(-0.99999, 0.99999).asin());
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
