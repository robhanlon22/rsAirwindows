//! kCyberCity · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, math, noise,
    reverb::{
        matrix::Topology,
        stage::{Darken, Rate, Stage, Venue},
    },
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(metadata::METADATA);

#[cfg(not(test))]
mod entry {
    #[cfg(feature = "au")]
    airwindows_au::export!(super::DESCRIPTOR);
    #[cfg(feature = "vst3")]
    airwindows_vst3::export!(super::DESCRIPTOR);
}

#[cfg(test)]
airwindows_validation::processor_tests!(DESCRIPTOR);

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
    noise: noise::Stereo,
    filter: Darken,
}

impl Kernel<3> for State {
    fn reset(&mut self) {
        self.room.reset();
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
