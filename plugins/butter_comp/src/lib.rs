//! ButterComp · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Kernel, Precision, linked::butter, math, noise};

airwindows_dsp::plugin!(stereo, airwindows_dsp::ramp::Continuous<State, 2>, metadata::METADATA);

#[derive(Debug, Default)]
struct State {
    silence: airwindows_dsp::stages::StereoSilence,
    channels: [butter::Channel<1>; 2],
    noise: noise::Stereo,
}

impl Kernel<2> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 2],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[compress, wet] = params;
        let settings = butter::Settings::new(compress, math::scale(sample_rate));
        if compress == 0. && self.channels.iter().all(butter::Channel::neutral) {
            self.silence.count_block([left, right]);
            for (l, r) in left.iter_mut().zip(right) {
                let dry = self.noise.input(*l, *r);
                [*l, *r] = self
                    .noise
                    .output(math::mix(dry, dry, f64::from(wet)), precision);
            }
            return;
        }
        self.silence
            .visit_at(left, right, settings.hold, |l, r, past_hold| {
                let dry = self.noise.input(*l, *r);
                let frame = std::array::from_fn(|i| {
                    self.channels[i].fixed(past_hold[i], dry[i], &settings)
                });
                [*l, *r] = self
                    .noise
                    .output(math::mix(dry, frame, f64::from(wet)), precision);
            });
    }
}
