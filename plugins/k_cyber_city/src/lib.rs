//! kCyberCity · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::reverb::matrix::Topology;
use airwindows_dsp::reverb::stage::{Darken, Rate, Stage, Venue};
use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "kCyberCity",
    "rskgai",
    &[
        Parameter::new("Regen", 0.5),
        Parameter::new("Positin", 1.0),
        Parameter::new("Dry/Wet", 0.5),
    ],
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

struct State {
    room: Stage<CyberCity>,
    noise: noise::Stereo,
    filter: Darken,
}

impl Default for State {
    fn default() -> Self {
        Self {
            room: Stage::new(None),
            noise: Default::default(),
            filter: Default::default(),
        }
    }
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.room = Stage::new(Some(&mut self.room));
        self.noise = Default::default();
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
        let scale = math::scale(sample_rate);
        let rate = Rate::city(scale);
        let tuning = self.room.tune(position, regen, rate);
        let wet = f64::from(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let room = self
                .room
                .process(dry, &tuning, &self.noise, std::convert::identity);
            let output = self.filter.process(room, scale, 0.09384);
            let frame = std::array::from_fn(|ch| output[ch] * wet + dry[ch] * (1.0 - wet));
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}
