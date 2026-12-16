//! SmoothEQ3 · Airwindows (MIT)
#![forbid(unsafe_code)]

mod metadata;

use airwindows_dsp::{Descriptor, Kernel, Precision, noise};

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

use airwindows_dsp::filters::crossover::{Crossover, OnePole, Tuning, cubic_gain, pole};

#[derive(Default)]
struct State {
    crossover: Crossover<2>,
    finish: OnePole<2>,
    noise: noise::Stereo,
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
        let [treble, mid, bass] = params.map(cubic_gain);
        let levels = [treble, mid];
        let frequencies = [4000.0 / rate, 200.0 / rate];
        let poles = frequencies.map(pole);
        let tuning = Tuning::new(frequencies, [1.0; 2]);
        for (l, r) in left.iter_mut().zip(right) {
            let input = self.noise.input(*l, *r);
            let bands = self.crossover.split(input, &tuning).mix(levels, bass);
            let frame = self.finish.split(bands, poles).mix(levels, bass);
            [*l, *r] = self.noise.output(frame, precision);
        }
    }
}
