//! kRockstar · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    reverb::{
        self,
        matrix::Topology,
        stage::{Darken, Rate, Stage, Venue},
    },
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Wet<State, 4, 3, 48000>, 4, 0b1000>,
    metadata::METADATA
);

struct Rockstar;

impl Venue for Rockstar {
    const LENGTHS: [[usize; 6]; 6] = reverb::stage::ROCKSTAR_DELAYS;
    const COLOR_PERIOD: u8 = 13;
    const COLOR_STEP: f64 = 0.125;
    const FEEDBACK_PERIOD: u8 = 4;
    const FEEDBACK_STEP: f64 = 7.629394531e-06;
    const MAX_FEEDBACK: f64 = 0.0013425;
    const VOLUME: f64 = 0.001953125;

    fn boost(quiet: f64) -> f64 {
        (1.0 - quiet * quiet) * 0.0002
    }

    fn topology(noise: f64) -> Topology {
        Topology::AveragedHouseholder { noise }
    }
}

#[derive(Default)]
struct State {
    room: Stage<Rockstar>,
    filter: Darken,
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.room.reset();
        self.filter = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[regen, position, derez, mix] = params;
        let tuning = self.room.tune(position, regen, Rate::rockstar(derez));
        self.room.render(
            precision,
            sample_rate,
            mix,
            &tuning,
            [left, right],
            (std::convert::identity, |room| {
                self.filter.process(room, 1., 0.096)
            }),
        );
    }
}

#[test]
fn digital_silence_does_not_feed_the_late_network() {
    airwindows_validation::checks::recovery::assert_quiet_room(&DESCRIPTOR);
}
