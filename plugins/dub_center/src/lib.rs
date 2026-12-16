//! DubCenter · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, linked::dub, noise};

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
    crossover: dub::Crossover,
    center: dub::Bass,
    noise: noise::Stereo,
}

impl Kernel<10> for State {
    fn render(
        &mut self,
        precision: Precision,
        sample_rate: f64,
        params: &[f32; 10],
        left: &mut [f64],
        right: &mut [f64],
    ) {
        let settings = dub::Settings::new(params, sample_rate);
        for (l, r) in left.iter_mut().zip(right) {
            let dry = self.noise.input(*l, *r);
            let (high, low) = self.crossover.split(dry, &settings);
            let bass = self.center.process(
                (low[0] + low[1]) / 2.0,
                (dry[0] + dry[1]) * 5.0,
                self.noise.left,
                &settings,
            );
            let mixed = settings.mix(dry, high, [bass; 2]);
            [*l, *r] = self.noise.output(mixed, precision);
        }
    }
}
