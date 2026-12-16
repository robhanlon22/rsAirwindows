//! TubeDesk · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, console::desk, math, noise};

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

#[derive(Default)]
struct State {
    noise: noise::Stereo,
    desks: [desk::Desk; 2],
    envelope: desk::Envelope<2450>,
}

impl Kernel<0> for State {
    fn reset(&mut self) {
        self.envelope.clear();
        self.desks = Default::default();
        self.noise = Default::default();
    }

    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        _params: &[f32; 0],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let scale = math::scale(rate);
        let response = desk::Response::new(scale, 0.5, 0.128, 0.105);
        let depth = ((549.0 * scale) as usize).clamp(1, 2440);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let driven = self.envelope.apply(input, depth, 0.4384938);
            let output =
                std::array::from_fn(|i| self.desks[i].process(input[i], driven[i], &response));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
