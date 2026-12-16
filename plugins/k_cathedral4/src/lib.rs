//! kCathedral4 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    reverb::{
        Diffusion, Early,
        render::{PearChain, PredelayedRoom},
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

const LATE: [[usize; 6]; 6] = [
    [102, 444, 1196, 273, 655, 99],
    [1419, 952, 10, 314, 545, 1387],
    [2955, 3113, 2534, 2671, 34, 670],
    [341, 237, 63, 2009, 2006, 363],
    [1107, 1500, 1491, 11, 1070, 29],
    [2374, 592, 1671, 270, 1632, 2278],
];
const EARLY: [[usize; 3]; 3] = [[2278, 2955, 3113], [2009, 2374, 2671], [1671, 2006, 2534]];

struct State {
    room: PredelayedRoom,
    filters: PearChain<2>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            room: PredelayedRoom::new(Early::fixed(EARLY, Diffusion::Householder), LATE),
            filters: Default::default(),
        }
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.room.reset();
        self.filters = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 6],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let frequency = f64::from(params[2]).powf(3.0) + 0.025;
        self.room.render(
            precision,
            sample_rate,
            params,
            -0.125,
            [left, right],
            |early| self.filters.process(early, frequency, [1.0; 2]),
        );
    }
}
