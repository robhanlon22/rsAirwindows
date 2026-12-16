//! Console6Channel · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, console::strip::LinearControl, noise, ramp};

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

#[derive(Debug, Default)]
struct State {
    trim: LinearControl,
    noise: noise::Stereo,
}

impl Kernel<1> for State {
    fn render(
        &mut self,
        precision: Precision,
        _sample_rate: f64,
        params: &[f32; 1],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[control_input] = params;
        self.trim.set(f64::from(control_input));
        for (l, r, ramp) in ramp::frames(left, right) {
            let gain = self.trim.at(ramp);
            let output = self.noise.input(*l, *r).map(|sample| encode(sample * gain));
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}

fn encode(sample: f64) -> f64 {
    let x = sample.clamp(-1.0, 1.0);
    x * (2.0 - x.abs())
}
