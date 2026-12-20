//! TapeHack2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, math, noise, tape};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 3>, metadata::METADATA);

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    channels: [tape::Saturation; 2],
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [gain, trim, wet] = params.map(f64::from);
        let drive = gain * 10.0;
        let pad = trim * 0.9239;
        let scale = math::scale(rate);
        for channel in &mut self.channels {
            channel.prepare(scale);
        }
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = std::array::from_fn(|i| {
                let shaped = self.channels[i].saturate(input[i] * drive);
                shaped * pad * wet + input[i] * (1.0 - wet)
            });
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

#[test]
fn wider_averages_do_not_replay_old_audio_after_a_rate_change() {
    airwindows_validation::checks::assert_rate_return::<State, _>(std::array::from_fn(|i| {
        DESCRIPTOR.params[i].default
    }));
}
