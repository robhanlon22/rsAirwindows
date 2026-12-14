//! XRegion · Airwindows (MIT)
use crate::filters::regions::{Bands, Region};
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "XRegion",
    "rsxreg",
    &[
        Parameter::new("Gain", 0.5),
        Parameter::new("First", 0.5),
        Parameter::new("Last", 0.5),
        Parameter::new("Nuke", 0.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);

#[derive(Default)]
struct State {
    region: Region,
    noise: crate::noise::Stereo,
}

impl Kernel<5> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 5],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [input, first, last, poles, wet] = params.map(f64::from);
        let bands = Bands::new(sample_rate, first, last, poles);
        let gain = (input + 0.5).powf(4.0);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let filtered = self.region.process(dry.map(|x| x * gain), &bands);
            let output = filtered.map(crate::clip::sine);
            [*l, *r] = self
                .noise
                .output(crate::math::mix(dry, output, wet), precision);
        }
    }
}
