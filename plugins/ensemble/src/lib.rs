//! Ensemble · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{
    Descriptor, Kernel, Parameter, Precision,
    delay::modulation::{ChorusLine, advance_phase},
    math, noise,
};

use std::f64::consts::FRAC_PI_2;

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor = Descriptor::stereo::<State, _>(
    "Ensemble",
    "rsensm",
    &[
        Parameter::new("Ensemble", 0.5)
            .curve(|x| (x * 46.0 + 2.9).floor())
            .unit("vox"),
        Parameter::new("Fullness", 0.0),
        Parameter::new("Brighten", 1.0),
        Parameter::new("Dry/Wet", 1.0),
    ],
);
// The 48th voice reads at most 49 * 0.002 / 0.4^10 frames back,
// plus the two older samples for interpolation.
const SPAN: usize = 1024;

#[derive(Debug)]
struct State {
    delay: ChorusLine<SPAN>,
    sweep: [f64; 48],
    noise: noise::Stereo,
}
impl Default for State {
    fn default() -> Self {
        Self {
            delay: Default::default(),
            sweep: [FRAC_PI_2; 48],
            noise: Default::default(),
        }
    }
}
impl Kernel<4> for State {
    fn reset(&mut self) {
        self.delay.reset();
        self.sweep = [FRAC_PI_2; 48];
        self.noise = Default::default();
    }
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 4],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let [voices, fullness, brighten, wet] = *params;
        let speed = (0.4 + f64::from(fullness / 12.0)).powf(10.0) * math::scale(rate);
        let depth = 0.002 / speed;
        let count = (f64::from(voices) * 46.0 + 2.9).floor();
        let spacing = std::f64::consts::PI / count;
        let volume = 4.0 * count.sqrt();
        let mut taps = [(0.0, 0.0, 0.0); 48];
        let active = &mut taps[..count as usize];
        for (index, voice) in active.iter_mut().enumerate() {
            let n = (index + 1) as f64;
            *voice = (depth * n, spacing * index as f64, speed / (1.0 + n / count));
        }
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.float_history_input(*l, *r);
            let mut sum = self.delay.record(dry, f64::from(brighten));
            for (&(start, phase, step), sweep) in active.iter().zip(&mut self.sweep) {
                self.delay
                    .add(&mut sum, start + depth * (*sweep + phase).sin());
                advance_phase(sweep, step);
            }
            let mixed = math::mix(dry, sum.map(|x| x / volume), f64::from(wet));

            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
