//! Console0Channel · Airwindows (MIT)
use crate::console;
use crate::{bit_shift, Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Console0Channel",
    "rscn0c",
    &[Parameter::new("Vol", 0.5), Parameter::new("Pan", 0.5)],
);

#[derive(Default)]
struct State {
    noise: crate::noise::Stereo,
    pre: console::Average,
    post: console::Average,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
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
