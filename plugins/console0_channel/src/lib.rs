//! Console0Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::console;
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, bit_shift, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Console0Channel",
    "rscn0c",
    &[Parameter::new("Vol", 0.5), Parameter::new("Pan", 0.5)],
);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    pre: console::Average,
    post: console::Average,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        _rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[volume, pan] = params;
        let gain = bit_shift::pan(bit_shift::volume_steps(volume), pan);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let smooth = self.pre.push(input);
            let shaped = std::array::from_fn(|i| console::curve::zero_channel(smooth[i] * gain[i]));
            let output = self.post.push(shaped);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
