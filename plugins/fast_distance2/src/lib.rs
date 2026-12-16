//! FastDistance2 · Airwindows (MIT)
#![forbid(unsafe_code)]

use airwindows_dsp::{Descriptor, Kernel, Parameter, Precision, math, noise, propagation};

/// Host metadata and constructor for this processor.
pub const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("FastDistance2", "rsfds2", &[Parameter::new("Distnce", 0.0)]);

#[derive(Default)]
struct State {
    channels: [propagation::FastDistance; 2],
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let distance = f64::from(1.0 - params[0]).powf(math::scale(sample_rate) + 1.0) as f32;
        let single = precision.is_single();
        for (l, r) in left.iter_mut().zip(right) {
            let rounded = |x: f64| if single { f64::from(x as f32) } else { x };
            let dry = self.noise.float_history_input(rounded(*l), rounded(*r));
            let frame =
                std::array::from_fn(|ch| self.channels[ch].process(dry[ch], distance, precision));
            [*l, *r] = self
                .noise
                .output_decorrelated(frame, precision)
                .map(rounded);
        }
    }
}
