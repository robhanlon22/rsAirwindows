//! PrimeFIR · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, math, noise,
    sinc::{Filter, PRIME, Spacing},
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "PrimeFIR",
    "rsprif",
    &[
        Parameter::new("Freq", 1.0),
        Parameter::new("Window", 0.5),
        Parameter::new("Prime", 0.0),
    ],
);

#[derive(Debug)]
struct State {
    filter: Filter,
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            filter: Filter::new(&PRIME),
            noise: noise::Stereo::default(),
        }
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.filter.reset();
        self.noise = noise::Stereo::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[freq, width, spacing] = params;
        let scale = math::scale(sample_rate);
        let length = (f64::from(width) * 256.0 * scale) as usize;
        let (mode, trim) = if spacing >= 0.5 {
            (Spacing::Sparse, 0.5)
        } else {
            (Spacing::Uniform, 0.25)
        };
        let mut response = self.filter.tune(length, freq, scale, mode);
        let gain = response.frequency().sqrt();
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let (sum, _) = response.process(dry);
            let frame = sum.map(|x| x * trim * gain);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
