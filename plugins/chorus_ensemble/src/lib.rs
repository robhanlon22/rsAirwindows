//! ChorusEnsemble · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision, math, noise, propagation::ChorusLine,
};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "ChorusEnsemble",
    "rschen",
    &[
        Parameter::new("Speed", 0.5),
        Parameter::new("Range", 0.5),
        Parameter::new("Dry/Wet", 0.8),
    ],
);
use std::f64::consts::{FRAC_PI_2, TAU};
const SPAN: usize = 8176;

#[derive(Debug)]
struct State {
    delay: ChorusLine<SPAN>,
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
        let range = range.powf(3.0) * SPAN as f64 * 0.12;
        let depth = range * wet;
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.float_history_input(*l, *r);
            self.delay.record(dry, wet);
            let mut sum = [0.0; 2];
            let head = self.delay.next_slot();
            for phase in [0.0, 1.0, 2.0, 3.0] {
                head.add(
                    &mut sum,
                    range * (phase + 1.0) + depth * (self.sweep + phase).sin(),
                );
            }
            advance(&mut self.sweep, speed);
            let mixed = math::mix(dry, sum.map(|x| x * 0.125), wet);

            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}

fn advance(phase: &mut f64, speed: f64) {
    *phase += speed;
    if *phase > TAU {
        *phase -= TAU;
    }
}
