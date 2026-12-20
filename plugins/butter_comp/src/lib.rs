//! ButterComp · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Precision, linked::butter, math, noise, ramp};

airwindows_dsp::plugin!(
    stereo,
    ramp::Continuous<ramp::Batched<State>, 2>,
    metadata::METADATA
);

#[derive(Debug, Default)]
struct State {
    silence: airwindows_dsp::stages::StereoSilence,
    channels: [butter::Channel<1>; 2],
    noise: noise::Stereo,
}

impl ramp::Segments<2> for State {
    fn process<'a>(
        &mut self,
        precision: Precision,
        rate: f64,
        segments: impl ExactSizeIterator<Item = ramp::Segment<'a, 2>>,
    ) {
        let setup = butter::Settings::at_scale(math::scale(rate));
        for (params, left, right) in segments {
            let &[compress, wet] = params;
            let settings = setup(compress);
            if compress == 0. && self.channels.iter().all(butter::Channel::neutral) {
                self.silence.count_block([left, right]);
                for (l, r) in left.iter_mut().zip(right) {
                    let dry = self.noise.input(*l, *r);
                    [*l, *r] = self
                        .noise
                        .output(math::mix(dry, dry, f64::from(wet)), precision);
                }
                continue;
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
}
