//! IronOxideClassic · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, math, noise, tape};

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
    oxide: tape::Oxide,
}

impl Kernel<3> for State {
    fn render(
        &mut self,
        precision: Precision,
        rate: f64,
        params: &[f32; 3],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let &[drive, speed, trim] = params;
        let input_gain = 10_f64.powf((f64::from(drive) * 36.0 - 18.0) / 20.0);
        let output_gain = 10_f64.powf((f64::from(trim) * 36.0 - 18.0) / 20.0);
        let scale = math::scale(rate);
        let ips = tape::inches_per_second(speed);
        let response = tape::OxideResponse::new(ips, ips, scale);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let output = self
                .oxide
                .process(input, input_gain, &response)
                .map(|x| x * output_gain);
            [*l, *r] = self.noise.output(output, precision);
        }
    }
}
