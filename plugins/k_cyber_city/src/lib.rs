//! kCyberCity · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Kernel, Precision,
    reverb::{
        matrix::Topology,
        stage::{Darken, Rate, Stage, Venue},
    },
};

airwindows_dsp::plugin!(
    stereo,
    airwindows_dsp::ramp::Continuous<airwindows_dsp::resample::Wet<State, 3, 2, 44100>, 3, 0b100>,
    metadata::METADATA
);

struct CyberCity;

impl Venue for CyberCity {
    const LENGTHS: [[usize; 6]; 6] = [
        [1903, 19, 23, 29, 830, 1449],
        [41, 43, 47, 1327, 2178, 1657],
        [2114, 384, 73, 79, 3309, 2083],
        [632, 302, 239, 445, 635, 113],
        [127, 131, 2990, 70, 1880, 151],
        [222, 24, 2801, 460, 3425, 181],
    ];
    const COLOR_PERIOD: u8 = 19;
    const COLOR_STEP: f64 = 0.08625;
    const FEEDBACK_PERIOD: u8 = 7;
    const FEEDBACK_STEP: f64 = 2.1e-05;
    const MAX_FEEDBACK: f64 = 0.0013425;
    const VOLUME: f64 = 0.001953125;

    fn boost(quiet: f64) -> f64 {
        (1.0 - quiet * quiet * quiet) * 0.00058
    }

    fn topology(noise: f64) -> Topology {
        Topology::AveragedHouseholder { noise }
    }
}

#[derive(Default)]
struct State {
    room: Stage<CyberCity>,
    filter: Darken,
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.room.reset();
        self.filter = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[regen, position, mix] = params;
        let tuning = self.room.tune(position, regen, Rate::city());
        self.room.render(
            precision,
            sample_rate,
            mix,
            &tuning,
            [left, right],
            (std::convert::identity, |room| {
                self.filter.process(room, 1., 0.09384)
            }),
        );
    }
}

#[test]
fn digital_silence_does_not_feed_the_late_network() {
    airwindows_validation::checks::recovery::assert_quiet_room(&DESCRIPTOR);
}
