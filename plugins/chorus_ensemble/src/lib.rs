//! ChorusEnsemble · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{
    Descriptor, Kernel, Precision,
    delay::modulation::{ChorusLine, advance_phase},
    math, noise,
};
use std::f64::consts::FRAC_PI_2;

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

// The original tuning uses a span of 8,176 samples.
const RANGE_SCALE: f64 = 8176.;

#[derive(Debug)]
struct State {
    delay: ChorusLine<8192>,
    sweep: f64,
    noise: noise::Stereo,
}
impl Default for State {
    fn default() -> Self {
        Self {
            delay: Default::default(),
            sweep: FRAC_PI_2,
            noise: Default::default(),
        }
    }
}
impl Kernel<3> for State {
    fn reset(&mut self) {
        self.delay.reset();
        self.sweep = FRAC_PI_2;
        self.noise = Default::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [speed, range, wet] = params.map(f64::from);
        let speed = speed.powf(3.0) * 0.001 * math::scale(rate);
        let range = range.powf(3.0) * RANGE_SCALE * 0.12;
        let depth = range * wet;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.float_history_input(*l, *r);
            self.delay.record(dry, wet);
            let mut sum = [0.0; 2];
            for phase in [0., 1., 2., 3.] {
                let offset = range * (phase + 1.) + depth * (self.sweep + phase).sin();
                // These taps historically start one slot ahead of the write.
                // Stop at the newest sample instead of reading the previous lap.
                self.delay.add(&mut sum, (offset - 1.).max(0.));
            }
            advance_phase(&mut self.sweep, speed);
            let mixed = math::mix(dry, sum.map(|x| x * 0.125), wet);

            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
