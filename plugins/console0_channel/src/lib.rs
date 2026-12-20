//! Console0Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, bit_shift, console, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::resample::MinimumRate<State,2,96000>, metadata::METADATA);

#[derive(Default)]
struct State {
    gains: airwindows_dsp::ramp::Gains<2>,
    noise: noise::Stereo,
    pre: airwindows_dsp::delay::Fir<8>,
    post: airwindows_dsp::delay::Fir<8>,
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
        let taps = airwindows_dsp::delay::Weights::new(rate / 96000., [0.5, 0.5]);
        let gain = bit_shift::pan(bit_shift::volume_steps(volume), pan);
        for (l, r) in left.iter_mut().zip(right) {
            let gain = self.gains.follow(gain, rate);
            let input = self.noise.input(*l, *r);
            let smooth = self.pre.process(input, &taps);
            let shaped = std::array::from_fn(|i| console::curve::zero_channel(smooth[i] * gain[i]));
            let output = self.post.process(shaped, &taps);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
