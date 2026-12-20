//! Console0Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, bit_shift, console, noise};

airwindows_dsp::plugin!(stereo, State, metadata::METADATA);

#[derive(Default)]
struct State {
    gains: airwindows_dsp::ramp::Gains<2>,
    noise: noise::Stereo,
    pre: console::Average,
    post: console::Average,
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
        let &[volume, pan] = params;
        let gain = bit_shift::pan(bit_shift::volume_steps(volume), pan);
        for (l, r) in left.iter_mut().zip(right) {
            let gain = self.gains.follow(gain, rate);
            let input = self.noise.input(*l, *r);
            let smooth = self.pre.push(input);
            let shaped = std::array::from_fn(|i| console::curve::zero_channel(smooth[i] * gain[i]));
            let output = self.post.push(shaped);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
