//! PurestDrive · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console::Drive;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("PurestDrive", "rspurd", &[Parameter::new("Drive", 0.0)]);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    drive: [Drive; 2],
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let intensity = f64::from(params[0]);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| self.drive[i].blend(input[i], intensity));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
