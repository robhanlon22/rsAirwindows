//! kRockstar · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, noise,
    reverb::{
        self,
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
    noise: noise::Stereo,
    filter: Darken,
}

impl Kernel<4> for State {
    fn reset(&mut self) {
        self.room.reset();
        self.noise = Default::default();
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
        let scale = (1.0 / 48000.0) * sample_rate;
        let rate = Rate::rockstar(derez, scale);
        let tuning = self.room.tune(position, regen, rate);
        let wet = f64::from(mix);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let room = self
                .room
                .process(dry, &tuning, &self.noise, std::convert::identity);
            let output = self.filter.process(room, scale, 0.096);
            let frame = std::array::from_fn(|ch| output[ch] * wet + dry[ch] * (1.0 - wet));
            [*l, *r] = self.noise.output_decorrelated(frame, precision);
        }
    }
}
