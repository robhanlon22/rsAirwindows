//! kGuitarHall2 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision, math,
    reverb::{
        Clock, Early, FirstTap,
        render::{Interpolator, PearChain, Reflections, regeneration},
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
    [1315, 32, 459, 97, 358, 65],
    [47, 67, 1146, 312, 296, 17],
    [35, 1162, 1060, 355, 56, 250],
    [161, 8, 45, 545, 543, 203],
    [590, 24, 121, 35, 52, 874],
    [15, 574, 343, 24, 102, 1168],
];

struct State {
    interpolator: Interpolator,
    room: Reflections,
    filters: PearChain<3>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            interpolator: Interpolator::default(),
            room: Reflections::new(Early::variable(LATE), LATE),
            filters: Default::default(),
        }
    }
}

impl Kernel<6> for State {
    fn reset(&mut self) {
        self.interpolator = Interpolator::default();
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
        const SENSITIVITY: [f64; 3] = [0.125, 1.0, 1.0];
        let &[regen, rate, filter, early, position, mix] = params;
        let regen = regeneration(regen);
        let rate = Clock::new(rate, Some(math::scale(sample_rate)));
        let frequency = f64::from(filter) + 0.02;
        let early_level = f64::from(early);
        self.room.early.set_position(position);
        let wet = f64::from(mix);
        self.interpolator
            .render(&rate, -0.0625, wet, precision, [left, right], |input| {
                self.room
                    .process(input, regen, early_level, FirstTap::Rectified, |early| {
                        self.filters.process(early, frequency, SENSITIVITY)
                    })
            });
    }
}
