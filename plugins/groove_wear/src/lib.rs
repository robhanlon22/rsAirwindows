//! GrooveWear · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Precision, math, ramp, vinyl::Wear};

airwindows_dsp::plugin!(stereo, Effect, metadata::METADATA);
type Effect = ramp::Continuous<ramp::Batched<State>, 2, 0b11>;

#[derive(Default)]
struct State(Wear);

impl ramp::Segments<2> for State {
    fn accepts_curve(rate: f64) -> bool {
        (rate / 44100.).fract() != 0.
    }
    fn process<'a>(
        &mut self,
        precision: Precision,
        rate: f64,
        segments: impl ExactSizeIterator<Item = ramp::Segment<'a, 2>>,
    ) {
        self.0.segments(precision, rate, segments, |amount| {
            math::stage_mix(amount).map(|wet| wet * 0.5)
        });
    }
}

#[test]
fn brief_returns_release_the_quiet_channel() {
    airwindows_validation::checks::assert_depth_release::<ramp::Batched<State>, _>([1., 1.], 1);
}
