//! FastDistance2 · Airwindows (MIT)
use crate::{Descriptor, Kernel, Parameter};

pub(super) const DESCRIPTOR: Descriptor =
    Descriptor::stereo::<State, _>("FastDistance2", "rsfds2", &[Parameter::new("Distnce", 0.0)]);

#[derive(Default)]
struct State {
    channels: [crate::propagation::FastDistance; 2],
    noise: crate::noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: crate::Precision,
        sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let distance =
            f64::from(1.0 - params[0]).powf(crate::math::scale(sample_rate) + 1.0) as f32;
        let single = precision.is_single();
        for (l, r) in left.iter_mut().zip(right) {
            let rounded = |x: f64| if single { f64::from(x as f32) } else { x };
            let dry = self.noise.input(rounded(*l), rounded(*r));
            let frame =
                std::array::from_fn(|ch| self.channels[ch].process(dry[ch], distance, single));
            [*l, *r] = self
                .noise
                .output_decorrelated(frame, precision)
                .map(rounded);
        }
    }
}
