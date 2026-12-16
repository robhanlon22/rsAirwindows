//! DubSub · Airwindows (MIT)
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

#[derive(Debug)]
struct State {
    crossover: dub::Crossover,
    bass: [dub::Bass; 2],
    residue: [i32; 2],
    noise: noise::Stereo,
}

impl Default for State {
    fn default() -> Self {
        Self {
            crossover: Default::default(),
            bass: Default::default(),
            residue: [0, 850010],
            noise: Default::default(),
        }
    }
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
            let dry = [
                noise::residue(*l, &mut self.residue[0]),
                noise::residue(*r, &mut self.residue[1]),
            ];
            let (high, low) = self.crossover.split(dry, &settings);
            let seeds = [self.noise.left, self.noise.right];
            let bass = std::array::from_fn(|i| {
                self.bass[i].process(low[i], dry[i] * 10.0, seeds[i], &settings)
            });
            [*l, *r] = self.noise.output(settings.mix(dry, high, bass), precision);
        }
    }
}
